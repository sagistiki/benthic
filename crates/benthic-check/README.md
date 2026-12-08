# benthic-check

Renders a screen built with [Benthic](https://sagistiki.github.io/benthic/) without a window, from the left and from the right, and reports what is wrong with it: text that does not read, hit areas under 24 points, spacing off the scale, cut text, overlapping controls, controls without a name, and a modal dialog open while the focus is outside it. A picture and a JSON report, for agents and tests.

```toml
[dev-dependencies]
benthic-check = "0.5"
```

```rust
let report = benthic_check::check(Default::default(), |ui| {
    ui.add(benthic::widgets::Button::new("Save"));
}).unwrap();
println!("{}", report.json());
```

## License

MIT or Apache-2.0, at your option.
