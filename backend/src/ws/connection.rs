use axum::{
    extract::{ws::{Message, WebSocket, WebSocketUpgrade}, Query, State},
    response::IntoResponse,
};
use futures::{sink::SinkExt, stream::StreamExt};
use serde::Deserialize;
use std::{collections::{HashMap, HashSet}, sync::Arc};
use tokio::{sync::broadcast::error::RecvError, task::AbortHandle};
use uuid::Uuid;

use crate::{errors::AppError, middleware::auth::{AuthUser, decode_jwt}, AppState};
use super::events::{ClientMessage, WsEvent};

#[derive(Deserialize)]
pub struct WsQuery {
    pub token: String,
}

pub async fn ws_handler( // handler ws = réceptionniste : il gère l'authentification en vérifiant le token via decode_jwt, si ok -> upgrade la requête http en connexion ws, sinon -> renvoie une erreur http
    ws: WebSocketUpgrade,
    Query(params): Query<WsQuery>,
    State(state): State<Arc<AppState>>,
) -> Result<impl IntoResponse, AppError> {
    let auth_user = decode_jwt(&params.token, &state.jwt_secret)?;
    Ok(ws.on_upgrade(move |socket| handle_socket(socket, auth_user, state)))
}

async fn handle_socket(socket: WebSocket, auth_user: AuthUser, state: Arc<AppState>) { // standardiste : chaque client connecté à son propre standardiste, si 100 users connectés, on aura 100 handle_socket qui tournent en parallèle

    let user_id = auth_user.user_id;
    let username = auth_user.username.clone();
    state.ws.connect(user_id); 

    let (mut ws_tx, mut ws_rx) = socket.split(); // ligne avec deux directions : on la sépare en deux, une pour écouter les messages du client (écouteur) et l'autre pour envoyer des messages au client (micro)
    let (fanin_tx, mut fanin_rx) = tokio::sync::mpsc::unbounded_channel::<String>(); // boite aux lettres interne au standardiste : tous les veilleurs (un par serveur subscribe) y déposent leurs messages (via fanin_tx) et un seul facteur les reçoit (fanin_rx) puis les envoie un par un au client (car on ne peut ne peux envoyer qu'un message à la fois au client, il faut donc faire du fanin pour éviter les conflits d'envoi)
    let write_task = tokio::spawn(async move { // facteur : attend devant la boite aux lettres et récupère les messages déposés puis les envoie un par un au client via ws_tx
        while let Some(json) = fanin_rx.recv().await {
            if ws_tx.send(Message::Text(json)).await.is_err() { break; }
        }
    });

    let mut user_rx = state.ws.get_or_create_user(user_id).subscribe();
    let user_tx = fanin_tx.clone();
    let user_task = tokio::spawn(async move { 
        loop {
            match user_rx.recv().await {
                Ok(event) => {
                    let json = serde_json::to_string(&event).unwrap_or_default();
                    if user_tx.send(json).is_err() { break; }
                }
                Err(RecvError::Lagged(n)) => {
                    eprintln!("ws lagged on user {}: missed {} events", user_id, n);
                    continue;
                }
                Err(RecvError::Closed) => break,
            }
        }
    }).abort_handle();

    let mut sub_handles: HashMap<Uuid, AbortHandle> = HashMap::new(); // registre des veilleurs actifs par server_id : permet de pouvoir arreter un veilleur spécifique quand le client envoie unsubscribe
    let mut subscribed_servers: HashSet<Uuid> = HashSet::new();

    while let Some(Ok(msg)) = ws_rx.next().await { // boucle principale : écoute les messages du client sur ws_rx tant que la connexion est ouverte
        
        match msg {
            Message::Text(text) => {
                let Ok(client_msg) = serde_json::from_str::<ClientMessage>(&text) else { continue; }; // on essaie de faire correspondre le message du client à la structure ClientMessage définie dans ws/events.rs, si ça ne correspond pas on ignore silencieusement le message
                
                match client_msg {
                    
                    ClientMessage::Subscribe { server_id } => {
                        if sub_handles.contains_key(&server_id) { continue; } // si un veilleur existe déjà pour ce server, on ne le double pas (pour éviter que les events arrivent en double)

                        let snapshot = WsEvent::PresenceSnapshot { server_id, user_ids: state.ws.presence_list(server_id) }; 
                        if let Ok(json) = serde_json::to_string(&snapshot) {
                            let _ = fanin_tx.send(json);
                        }

                        let mut rx = state.ws.get_or_create(server_id).subscribe(); // on récupère le haut-parleur du server (ou en crée un nouveau s'il n'existe pas encore) et on s'y abonne avec notre oreille rx
                        let tx = fanin_tx.clone(); // clone l'entrée de la boite aux lettres pour que chaque veilleur puisse déposer ses messages sans conflit
                        let handle = tokio::spawn(async move { // on embauche le veilleur pour ce server
                            loop { 
                                match rx.recv().await {
                                    Ok(event) => { // event reçu sur le haut-parleur, on le convertit en json et on le dépose dans la boite aux lettres pour qu'il soit envoyé au client
                                        let json = serde_json::to_string(&event).unwrap_or_default();
                                        if tx.send(json).is_err() { break; } // boite fermée, plus de client donc le veilleur s'arrête
                                    }
                                    Err(RecvError::Lagged(n)) => { // le client était trop lent et a manqué des events, on le signale dans les logs mais on continue d'essayer de lui envoyer les events suivants (mieux vaut rater des events que de perdre la connexion)
                                        eprintln!("ws lagged on server {}: missed {} events", server_id, n);
                                        continue;
                                    }
                                    Err(RecvError::Closed) => break, // par ex après un remove_server suite à delete_server, le server n'existe plus donc le veilleur s'arrête
                                }
                            }
                        }).abort_handle();
                        sub_handles.insert(server_id, handle); // on garde la télécommande du veilleur dans le registre pour pouvoir l'arrêter plus tard
                        subscribed_servers.insert(server_id); 

                        if state.ws.presence_join(server_id, user_id) { 
                            state.ws.emit(server_id, WsEvent::UserOnline { server_id, user_id });
                        }
                    }

                    ClientMessage::Unsubscribe { server_id } => { 
                        if let Some(handle) = sub_handles.remove(&server_id) { // on retrouve la télécommande dans le registre et on l'arrête
                            handle.abort();
                        }
                        if subscribed_servers.remove(&server_id) { 
                            if state.ws.presence_leave(server_id, user_id) { 
                                state.ws.emit(server_id, WsEvent::UserOffline { server_id, user_id });
                            }
                        }
                    }

                    ClientMessage::TypingStart { server_id, channel_id } => { 
                        if !subscribed_servers.contains(&server_id) { continue; } 
                        state.ws.emit(server_id, WsEvent::TypingStart { server_id, channel_id, user_id, username: username.clone() });
                    }

                    ClientMessage::Ping => { // pour maintenair la connexion et eviter que le client soit déconnecté pour inactivité, le client envoie des ping et le serveur répond par des pong
                        let _ = fanin_tx.send(r#"{"type":"pong"}"#.to_string());
                    }

                }
            }

            Message::Close(_) => break, // le client a fermé volontairement la connexion, on sort de la boucle pour nettoyer les tâches
            _ => {}
        }

    }

    for server_id in subscribed_servers.drain() { 
        if state.ws.presence_leave(server_id, user_id) {
            state.ws.emit(server_id, WsEvent::UserOffline { server_id, user_id });
        }
    }

    user_task.abort(); 
    for (_, handle) in sub_handles.drain() { handle.abort(); } // on arrête tous les veilleurs encore actifs et on ferme la boite aux lettres donc le facteur s'arrête après avoir terminé proprement ses derniers envois
    drop(fanin_tx);
    let _ = write_task.await;

    state.ws.disconnect(user_id); 
}