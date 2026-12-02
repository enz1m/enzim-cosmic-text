# Validation

These integration tests cover exclusion flow, wrapping, direction-sensitive
widths, emoji presentation, fontconfig fallback, raster settings, and hit testing.
Pull the Git LFS fixtures before running them.

```sh
cargo +1.95.0 test --locked --test flow_exclusions --test wrapped_clamp_space --test mixed_direction_width --test emoji_presentation --test fontconfig_script_fallback --test raster_preferences --test hit_padding
```
