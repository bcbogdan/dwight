use dwight_sdk::ui::{Preview, View, action, preview, row, text};
use dwight_sdk::{
    ActionOutcome, ActionRequest, Context, Plugin, Query, Result, ViewEffect, async_trait,
};

pub struct Hello;

const GREETINGS: &[(&str, &str)] = &[("en", "Hello"), ("es", "Hola"), ("fr", "Bonjour")];

fn greeting(id: &str) -> Result<&'static str> {
    GREETINGS
        .iter()
        .find(|(key, _)| *key == id)
        .map(|(_, title)| *title)
        .ok_or_else(|| "unknown greeting".into())
}

#[async_trait]
impl Plugin for Hello {
    async fn query(&self, _ctx: &Context, query: Query) -> Result<View> {
        let filter = query.text.to_lowercase();
        Ok(preview(
            GREETINGS
                .iter()
                .filter(|(_, title)| title.to_lowercase().contains(&filter))
                .map(|&(id, title)| {
                    row(id, title)
                        .lazy_preview(id)
                        .action(action("choose", "Choose greeting"))
                }),
        ))
    }

    async fn preview(&self, _ctx: &Context, token: &str) -> Result<Preview> {
        Ok(text(format!("{}, Dwight!", greeting(token)?)))
    }

    async fn execute(&self, _ctx: &Context, action: ActionRequest) -> Result<ActionOutcome> {
        if action.action_id != "choose" {
            return Err("unknown action".into());
        }
        let title = greeting(&action.item_id)?;
        Ok(ActionOutcome::new(title).effect(ViewEffect::Toast {
            message: format!("{title}, Dwight!"),
        }))
    }
}
