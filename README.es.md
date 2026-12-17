[English](README.md) · [Português](README.pt-BR.md)

![demo](assets/demo.gif)

# ARA 1037 — Atlas de Energía Solar

![logo](assets/logo.svg)

> Mapea la irradiación por región y ve el rendimiento de cada kWp.

## Qué hace

Un atlas regional con datos indicativos de irradiación y temperatura para cinco macrorregiones brasileñas. Elige la región en la cuadrícula (o en el formulario) y el tamaño del sistema para estimar la generación mensual y anual y la posición de la región en el ranking.

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Demostración determinista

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

## Cómo ejecutarlo

Local y privado: el servidor escucha solo en `127.0.0.1:10370`, solo biblioteca estándar, cero dependencias, sin llamadas de red, sin telemetría. La interfaz web es totalmente trilingüe (inglés por defecto, portugués y español en el selector, preferencia guardada en localStorage).

```console
$ make demo
$ make serve   # http://127.0.0.1:10370
$ ./bin/ara1037 --version
$ ./bin/ara1037 grafico assets/grafico.svg
```

## API

`GET /api/health` → `{"ok":true,"agente":"ara1037","porta":10370}` · `GET /api/demo` · `POST /api/lookup` con el JSON de ejemplo siguiente.

## Pruebas

`make check` ejecuta la suite de pruebas (incluida la verificación trilingüe de diccionarios/README), comprueba `assets/grafico.svg` byte a byte contra el comando `grafico` y ejecuta la demo y el comando principal con el ejemplo.

```console
$ make check
```

## Privacidad

Todo se ejecuta en tu máquina. Las entradas se procesan localmente y nunca se envían a ningún sitio.

## Los promedios regionales son datos indicativos de demostración, no mediciones oficiales. Para un proyecto real usa atlas solares oficiales (p. ej. INPE/LABREN) y una visita al sitio; el microclima y las sombras cambian el resultado.

Los promedios regionales son datos indicativos de demostración, no mediciones oficiales. Para un proyecto real usa atlas solares oficiales (p. ej. INPE/LABREN) y una visita al sitio; el microclima y las sombras cambian el resultado.

## Licencia

MIT © 2026 allyxzs. Ver [LICENSE](LICENSE).
