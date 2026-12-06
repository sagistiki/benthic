# Seeing and driving a running app

`egui_inspection` (0.38) serves an app's AccessKit tree, input and screenshots to an inspector such as the `egui_mcp` MCP server.

- In an eframe app: enable eframe's `inspection` feature and run with `EGUI_INSPECTION=1` (binds 127.0.0.1:5719; unset or `0` is off and production-safe).
- Or add the plugin: `ctx.add_plugin(egui_inspection::InspectionPlugin::new(Some("my app".to_owned())));`
- Keep it on loopback: a non-loopback address gives anyone who reaches the port full control, with no authentication.
- Screenshots need a visible window.

Photophore gives every control a role and a name, so the tree reads as the screen does: find "Save" by its name, not by coordinates.
