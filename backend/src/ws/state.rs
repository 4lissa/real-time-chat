use dashmap::DashMap;
use tokio::sync::broadcast;
use uuid::Uuid;
use super::events::WsEvent;

#[derive(Debug, Default)]
pub struct WsState { // liste les hauts parleurs associés à leurs server_id pour ensuite pouvoir les partager à tous les handlers via AppState
    channels: DashMap<Uuid, broadcast::Sender<WsEvent>>,
}

impl WsState {
    pub fn new() -> Self { Self::default() }

    pub(super) fn get_or_create(&self, server_id: Uuid) -> broadcast::Sender<WsEvent> { // méthode pour récupérer le haut parleur d'un server (si un autre user s'est déjà abonné), ou en créer un nouveau si il n'existe pas encore, et le retourner (clone du sender utilisé ensuite dans connection.rs pour s'abonner à ce haut parleur et recevoir les événements du server correspondant)
        self.channels
            .entry(server_id)
            .or_insert_with(|| broadcast::channel(64).0)
            .clone()
    }

    pub fn emit(&self, server_id: Uuid, event: WsEvent) {  // méthode qui permet de chercher le haut parleur d'un serveur et s'il existe de diffuser l'event à tous ceux qui écoutent
        if let Some(tx) = self.channels.get(&server_id) {
            let _ = tx.send(event);
        }
    }
}