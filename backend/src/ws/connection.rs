use axum::{
    extract::{ws::{Message, WebSocket, WebSocketUpgrade}, Query, State},
    response::IntoResponse,
};
use futures::{sink::SinkExt, stream::StreamExt};
use serde::Deserialize;
use std::sync::Arc;

use crate::{errors::AppError, middleware::auth::{AuthUser, decode_jwt}, AppState};
use super::events::ClientMessage;

#[derive(Deserialize)]
pub struct WsQuery {
    pub token: String,
}

pub async fn ws_handler( // ici mon handler ws gère l'authentification via ddecode_jwt et upgrade la connexion socket si auth réussie
    ws: WebSocketUpgrade,
    Query(params): Query<WsQuery>,
    State(state): State<Arc<AppState>>,
) -> Result<impl IntoResponse, AppError> {
    let auth_user = decode_jwt(&params.token, &state.jwt_secret)?;
    Ok(ws.on_upgrade(move |socket| handle_socket(socket, auth_user, state)))
}

async fn handle_socket(socket: WebSocket, _auth_user: AuthUser, state: Arc<AppState>) {
    let (mut ws_tx, mut ws_rx) = socket.split(); // on divise la connexion en deux parties : une pour envoyer des messages au client et une pour recevoir les messages du client
    let (fanin_tx, mut fanin_rx) = tokio::sync::mpsc::unbounded_channel::<String>(); // on crée une boite aux lettres pour que les differents serveurs puissent déposer leurs messages à envoyer au client via fanin_tx, et que le write_task (facteur) puisse les récupérer via fanin_rx (car on ne peut ne peux envoyer qu'un message à la fois au client, il faut donc faire du fanin pour éviter les conflits d'envoi)

    let write_task = tokio::spawn(async move { // facteur qui récupère les messages déposés dans la boite aux lettres fanin_rx et les envoie au client un par un via ws_tx
        while let Some(json) = fanin_rx.recv().await {
            if ws_tx.send(Message::Text(json)).await.is_err() { break; }
        }
    });

    let mut sub_tasks = tokio::task::JoinSet::<()>::new(); // registre ou chaque nouveau subscribe inscrira un veilleur pour écouter les événements du serveur correspondant

    while let Some(Ok(msg)) = ws_rx.next().await { // boucle ouverte sur ws_rx qui attend les messages du client
        match msg {
            Message::Text(text) => {
                let Ok(client_msg) = serde_json::from_str::<ClientMessage>(&text) else { continue; }; // on essaie de faire correspondre le message du client à la structure ClientMessage définie dans ws/events.rs, si ça ne correspond pas on ignore le message
                match client_msg {
                    ClientMessage::Subscribe { server_id } => { // le client subscribe à un server, on créer le haut parleur de ce serveur via get_or_create, on s'abonne à ce haut parleur pour recevoir les événements du serveur, et on crée une nouvelle tâche qui va écouter ces événements et les envoyer à fanin_tx pour qu'ils soient transmis au client
                        let mut rx = state.ws.get_or_create(server_id).subscribe(); // création d'une oreille personnel pour ce server qui écoute le haut parleur correspondant
                        let tx = fanin_tx.clone(); // clone l'entrée de la boite aux lettres pour que chaque veilleur puisse déposer ses messages sans conflit
                        sub_tasks.spawn(async move { // on embauche le veilleur pour ce serveur, on l'ajoute au registre sub_tasks et il s'endort en attendant qu'un événement arrive sur le haut parleur du serveur
                            while let Ok(event) = rx.recv().await { // dès qu'un événement arrive, le veilleur se réveille, le convertit en json et le dépose dans la boite aux lettres pour qu'il soit envoyé au client, si erreur la boite est fermée, plus de client donc le veilleur s'arrête
                                let json = serde_json::to_string(&event).unwrap_or_default();
                                if tx.send(json).is_err() { break; }
                            }
                        });
                    }
                    ClientMessage::Ping => { // pour maintenair la connexion et eviter que le client soit déconnecté pour inactivité, le client envoie des ping et le serveur répond par des pong
                        let _ = fanin_tx.send(r#"{"type":"pong"}"#.to_string());
                    }
                }
            }
            Message::Close(_) => break, // quand le client ferme la connexion socket, on sort de la boucle pour nettoyer les tâches et fermer la connexion proprement
            _ => {}
        }
    }

    sub_tasks.abort_all();
    drop(fanin_tx);
    let _ = write_task.await;
}
