//! Rows of tabs.

use leptos::prelude::*;
use tss_ui::{TabLink, TabRow};

use super::Part;

#[component]
pub fn Tabs() -> impl IntoView {
    view! {
        <Part id="tab-row" name="TabRow, TabLink">
            <TabRow label="Few tabs" class="panel-tabs">
                <TabLink href="#tab-row" current=true>"Overview"</TabLink>
                <TabLink href="#tab-row" current=false>"Slots"</TabLink>
                <TabLink href="#tab-row" current=false>"Info"</TabLink>
            </TabRow>
            <TabRow label="Many tabs">
                <TabLink href="#tab-row" current=false>"Mitgliederverwaltung"</TabLink>
                <TabLink href="#tab-row" current=false>"Benachrichtigungen"</TabLink>
                <TabLink href="#tab-row" current=false>"Einstellungen"</TabLink>
                <TabLink href="#tab-row" current=true>"Datenschutz"</TabLink>
            </TabRow>
        </Part>
    }
}
