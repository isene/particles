# Changelog

## 0.2.0 (2026-12-02)

- `particles --find TEXT` opens on what `/` finds: a particle, or a step
  of the zoom by name (`atom`, `nucleus`, `nucleon`, `quark`). With
  nothing found it opens as usual and says so.
- `/` finds the steps of the zoom too. `quark` is now the bottom step;
  `up quark` or `u` still finds the up quark.
- `particles --png FILE [--find TEXT] [--size 160x45]` writes that view
  as a picture and exits, with no terminal: a step of the zoom as the
  model the terminal draws in pixels, a particle as the chart with that
  particle lit.
