[Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

# ARA 1037 — Solar Energy Atlas

![logo](assets/logo.svg)

> Map irradiation by region and see what each kWp yields.

## What it does

A regional atlas with indicative irradiation and temperature data for five Brazilian macro-regions. Pick a region on the grid (or in the form) and a system size to estimate monthly and annual generation and the region's rank.

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Deterministic demo

```console
$ ./bin/ara1037 demo
{
  "agent": "ara1037",
  "reference_date": "2026-12-17",
  "input": {
    "kwp": 5,
    "region": "NE"
  },
  "result": {
    "region": "NE",
    "irradiation_kwh_m2_day": 5.9,
    "avg_temperature_c": 27,
    "performance_ratio": 0.814,
    "monthly_kwh_per_kwp": 144.1,
    "estimated_monthly_kwh": 720.4,
    "estimated_annual_kwh": 8644.7,
    "rank_of_5": 1
  }
}
```

## {
  "kwp": 5,
  "region": "NE"
}

`exemplo/exemplo.json`:

```json
{
  "kwp": 5,
  "region": "NE"
}
```

```console
$ ./bin/ara1037 lookup exemplo/exemplo.json
```

## Run it

Local and private: the server binds only to `127.0.0.1:10370`, standard library only, zero dependencies, no network calls, no telemetry. The web UI is fully trilingual (English by default, Português and Español in the selector, preference saved in localStorage).

```console
$ make demo
$ make serve   # http://127.0.0.1:10370
$ ./bin/ara1037 --version
$ ./bin/ara1037 grafico assets/grafico.svg
```

## API

`GET /api/health` → `{"ok":true,"agente":"ara1037","porta":10370}` · `GET /api/demo` · `POST /api/lookup` with the example JSON below.

## Tests

`make check` runs the test suite (including trilingual dictionary/README checks), verifies `assets/grafico.svg` byte-for-byte against the `grafico` command, and runs the demo and the main command on the example.

```console
$ make check
```

## Privacy

Everything runs on your machine. Inputs are processed locally and never sent anywhere.

## Regional averages are indicative demo data, not official measurements. For a real project use official solar atlases (e.g. INPE/LABREN) and a site survey; microclimate and shading change results.

Regional averages are indicative demo data, not official measurements. For a real project use official solar atlases (e.g. INPE/LABREN) and a site survey; microclimate and shading change results.

## License

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
