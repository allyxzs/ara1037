[English](README.md) · [Español](README.es.md)

![demo](assets/demo.gif)

# ARA 1037 — Atlas de Energia Solar

![logo](assets/logo.svg)

> Mapeie a irradiação por região e veja o rendimento de cada kWp.

## O que faz

Um atlas regional com dados indicativos de irradiação e temperatura para cinco macrorregiões brasileiras. Escolha a região na grade (ou no formulário) e o tamanho do sistema para estimar geração mensal e anual e a posição da região no ranking.

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Demonstração determinística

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

## Como rodar

Local e privado: o servidor escuta só em `127.0.0.1:10370`, só biblioteca padrão, zero dependências, sem chamadas de rede, sem telemetria. A interface web é totalmente trilíngue (inglês por padrão, português e espanhol no seletor, preferência salva em localStorage).

```console
$ make demo
$ make serve   # http://127.0.0.1:10370
$ ./bin/ara1037 --version
$ ./bin/ara1037 grafico assets/grafico.svg
```

## API

`GET /api/health` → `{"ok":true,"agente":"ara1037","porta":10370}` · `GET /api/demo` · `POST /api/lookup` com o JSON de exemplo abaixo.

## Testes

`make check` roda a suíte de testes (incluindo conferência trilíngue de dicionários/READMEs), verifica `assets/grafico.svg` byte a byte contra o comando `grafico` e executa a demo e o comando principal no exemplo.

```console
$ make check
```

## Privacidade

Tudo roda na sua máquina. As entradas são processadas localmente e nunca enviadas para lugar nenhum.

## As médias regionais são dados indicativos de demonstração, não medições oficiais. Para um projeto real use atlas solares oficiais (ex.: INPE/LABREN) e vistoria no local; microclima e sombreamento mudam o resultado.

As médias regionais são dados indicativos de demonstração, não medições oficiais. Para um projeto real use atlas solares oficiais (ex.: INPE/LABREN) e vistoria no local; microclima e sombreamento mudam o resultado.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
