use dashmap::DashMap;
use tokio::sync::broadcast;
use uuid::Uuid;
use super::events::WsEvent;

#[derive(Debug, Default)]
pub struct WsState { // état global des ws pouvant ensuite être partagé à tous les handlers via AppState
    channels: DashMap<Uuid, broadcast::Sender<WsEvent>>, // haut-parleurs par server_id
    user_channels: DashMap<Uuid, broadcast::Sender<WsEvent>>, // haut-parleurs personnels par user_id
    presence: DashMap<Uuid, DashMap<Uuid, usize>>, // présence en ligne par server_id
    connections: DashMap<Uuid, usize>, // nombre de connexions ouvertes par user_id au global
}

impl WsState {
    pub fn new() -> Self { Self::default() }

    pub(super) fn get_or_create(&self, server_id: Uuid) -> broadcast::Sender<WsEvent> { // appelé depuis connection.rs au moment d'un subscribe : on récupère le haut-parleur du server (ou en crée un si premier subscriber) et retourne un clone du sender pour que le veilleur puisse s'y abonner
        self.channels
            .entry(server_id)
            .or_insert_with(|| broadcast::channel(256).0)
            .clone()
    }

    pub fn emit(&self, server_id: Uuid, event: WsEvent) {  // appelé depuis les handlers après une action : on récupère le haut-parleur d'un server (s'il existe, sinon on ne fait rien) et on diffuse l'event à tous les clients subscribe qui écoutent
        if let Some(tx) = self.channels.get(&server_id) {
            let _ = tx.send(event);
        }
    }

    pub fn remove_server(&self, server_id: Uuid) { // appelé après delete_server : on supprime le haut-parleur d'un server supprimé ainsi tous les veilleurs encore subscribe reçoivent l'information et s'arrêtent proprement
        self.channels.remove(&server_id);
        self.presence.remove(&server_id);
    }

    pub(super) fn get_or_create_user(&self, user_id: Uuid) -> broadcast::Sender<WsEvent> { // appelé depuis connection.rs à l'ouverture d'une connexion : récupère le haut-parleur du user (ou en crée un s'il n'a pas encore d'onglet ouvert) pour que sa propre connexion s'y abonne et reçoive ses events ciblés
        self.user_channels
            .entry(user_id)
            .or_insert_with(|| broadcast::channel(64).0)
            .clone()
    }

    pub(super) fn emit_to_user(&self, user_id: Uuid, event: WsEvent) { // appelé depuis les handlers après une action ciblée sur un user : on récupère le haut-parleur du user (s'il existe, sinon on ne fait rien) et on lui envoie l'event ciblé pour que tous ses onglets reçoivent l'info
        if let Some(tx) = self.user_channels.get(&user_id) {
            let _ = tx.send(event);
        }
    }

    pub(super) fn connect(&self, user_id: Uuid) {
        *self.connections.entry(user_id).or_insert(0) += 1;
    }

    pub(super) fn disconnect(&self, user_id: Uuid) { 
        if let Some(mut count) = self.connections.get_mut(&user_id) {
            *count = count.saturating_sub(1);
            if *count == 0 {
                drop(count);
                self.connections.remove(&user_id);
                self.user_channels.remove(&user_id);
            }
        }
    }

    pub(super) fn presence_join(&self, server_id: Uuid, user_id: Uuid) -> bool { 
        let server_presence = self.presence.entry(server_id).or_default();
        let mut count = server_presence.entry(user_id).or_insert(0);
        *count += 1;
        *count == 1
    }

    pub(super) fn presence_leave(&self, server_id: Uuid, user_id: Uuid) -> bool { 
        let Some(server_presence) = self.presence.get(&server_id) else { return false; };
        let Some(mut count) = server_presence.get_mut(&user_id) else { return false; };
        *count = count.saturating_sub(1);
        if *count == 0 {
            drop(count);
            server_presence.remove(&user_id);
            return true;
        }
        false
    }

    pub(super) fn presence_list(&self, server_id: Uuid) -> Vec<Uuid> {
        self.presence
            .get(&server_id)
            .map(|m| m.iter().map(|e| *e.key()).collect())
            .unwrap_or_default()
    }
}