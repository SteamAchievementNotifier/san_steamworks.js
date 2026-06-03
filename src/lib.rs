use napi::bindgen_prelude::Error;
use napi_derive::napi;
use steamworks::AppId;
use steamworks::Client;
use log::{info,error};

pub mod client;

#[macro_use]
extern crate lazy_static;

#[napi]
pub fn init(app_id: Option<u32>) -> Result<(), Error> {
    if client::has_client() {
        client::drop_client();
    }

    let steam_client = match app_id {
        Some(app_id) => {
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| { Client::init_app(AppId(app_id)) })) {
                Ok(Ok(client)) => client,
                Ok(Err(err)) => return Err(Error::from_reason(err.to_string())),
                Err(_) => return Err(Error::from_reason(format!("Invalid or unsupported AppId: {app_id}")))
            }
        },
        None => Client::init().map_err(|e| Error::from_reason(e.to_string()))?,
    };

    steam_client.user_stats().request_user_stats(steam_client.user().steam_id().raw());
    steam_client.user_stats().request_global_achievement_percentages(move|result|{
        match result {
            Ok(id) => info!("GlobalAchievementPercentagesReady callback recieved for AppId {:?}",id),
            Err(err) => error!("Error calling RequestGlobalAchievementPercentages: {:?}",err),
        }
    });

    client::set_client(steam_client);
    Ok(())
}

#[napi]
pub fn restart_app_if_necessary(app_id: u32) -> bool {
    steamworks::restart_app_if_necessary(AppId(app_id))
}

#[napi]
pub fn run_callbacks() {
    client::get_client().run_callbacks();
}

pub mod api;
