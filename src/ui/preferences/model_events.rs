use super::model_fetch::fetch_models;
use super::*;
use std::time::Duration;

pub(super) fn setup_model_events(
    connection: &widgets::ConnectionWidgets,
    runtime: Handle,
    model_request: Rc<Cell<u64>>,
) {
    let debounce_request = Rc::new(Cell::new(0_u64));
    {
        let api_key = connection.api_key.clone();
        let model_selector = connection.model_selector.clone();
        let model_entry = connection.model_entry.clone();
        let model_row = connection.model_row.clone();
        let runtime = runtime.clone();
        let model_request = model_request.clone();
        let debounce_request = debounce_request.clone();
        connection.endpoint.connect_changed(move |entry| {
            let request = debounce_request.get().wrapping_add(1);
            debounce_request.set(request);
            let value = entry.text().to_string();
            let watched_endpoint = entry.clone();
            let api_key = api_key.clone();
            let model_selector = model_selector.clone();
            let model_entry = model_entry.clone();
            let model_row = model_row.clone();
            let runtime = runtime.clone();
            let model_request = model_request.clone();
            let debounce_request = debounce_request.clone();
            glib::timeout_add_local_once(Duration::from_millis(550), move || {
                if debounce_request.get() == request && watched_endpoint.text().as_str() == value {
                    fetch_models(
                        value,
                        api_key.text().to_string(),
                        runtime,
                        model_selector,
                        model_entry,
                        model_row,
                        model_request,
                    );
                }
            });
        });
    }

    {
        let endpoint = connection.endpoint.clone();
        let api_key = connection.api_key.clone();
        let model_selector = connection.model_selector.clone();
        let model_entry = connection.model_entry.clone();
        let model_row = connection.model_row.clone();
        let runtime = runtime.clone();
        let model_request = model_request.clone();
        connection.refresh_models.connect_clicked(move |_| {
            fetch_models(
                endpoint.text().to_string(),
                api_key.text().to_string(),
                runtime.clone(),
                model_selector.clone(),
                model_entry.clone(),
                model_row.clone(),
                model_request.clone(),
            );
        });
    }

    {
        let endpoint = connection.endpoint.clone();
        let api_key = connection.api_key.clone();
        let model_selector = connection.model_selector.clone();
        let model_entry = connection.model_entry.clone();
        let model_row = connection.model_row.clone();
        let runtime = runtime.clone();
        let model_request = model_request.clone();
        let focus = gtk::EventControllerFocus::new();
        let focused_api_key = api_key.clone();
        focus.connect_leave(move |_| {
            fetch_models(
                endpoint.text().to_string(),
                focused_api_key.text().to_string(),
                runtime.clone(),
                model_selector.clone(),
                model_entry.clone(),
                model_row.clone(),
                model_request.clone(),
            );
        });
        connection.api_key.add_controller(focus);
    }
}
