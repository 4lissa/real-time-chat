use dashmap::DashMap;
use tokio::sync::broadcast;
use uuid::Uuid;
use super::events::WsEvent;

#[derive(Debug, Default)]
pub struct WsState { // liste des hauts parleurs associés à leurs server_id pour ensuite pouvoir les partager à tous les handlers via AppState
    channels: DashMap<Uuid, broadcast::Sender<WsEvent>>,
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
    }
}