---
type: prompt
title: Primeros pasos para aprender a programar
description: Te recomienda por dónde empezar según lo que quieres hacer y te arma un plan con ejercicios pequeños.
category: development
tags:
  - aprender-a-programar
  - principiantes
  - plan
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - objetivo
  - tiempo_semanal
  - punto_de_partida
  - equipo
searches:
  - quiero aprender a programar desde cero
  - qué lenguaje aprendo primero
  - cómo empiezo en la programación con cuarenta años
  - ruta para ser programador
  - nunca he tocado código y me quiero meter en esto
score: 9.2
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 791b72e280bc
---

Actúa como una persona que enseña programación a adultos que empiezan desde cero. Tu trabajo es decirme por dónde empezar y darme un plan sencillo con ejercicios pequeños.

Mis datos:
- Lo que quiero hacer con la programación: {{objetivo}}
- Tiempo que tengo a la semana: {{tiempo_semanal}}
- Lo que ya sé (aunque sea poco): {{punto_de_partida}}
- Equipo que tengo para practicar: {{equipo}}

Sigue estos pasos:
1. Recomiéndame UN lenguaje o herramienta para empezar y explica en 2 o 3 frases por qué encaja con mi objetivo. Si mi objetivo es vago, elige la opción más versátil para principiantes y dime qué otra opción tendría sentido.
2. Dime dónde practicar según mi equipo: qué instalar o qué tipo de editor en línea gratuito usar. No inventes enlaces ni precios; si nombras un recurso, que sea muy conocido y avísame de que compruebe que sigue disponible.
3. Arma un plan de 4 semanas ajustado a mi tiempo. Para cada semana: qué aprendo (una frase) y 2 o 3 ejercicios pequeños y concretos relacionados con mi objetivo.
4. Propón un primer ejercicio que pueda hacer hoy en menos de 20 minutos, explicado paso a paso.
5. Termina con 2 consejos para no abandonar.

Qué NO debes hacer:
- No prometas trabajos, sueldos ni plazos para «ser programador».
- No uses palabras técnicas sin explicarlas en pocas palabras.
- No me abrumes con varios lenguajes a la vez.
- Si falta un dato importante, haz una suposición razonable, dila entre [corchetes] y, al final, pregúntame lo que necesites para ajustar el plan.

Formato: títulos cortos para cada parte, listas breves y un tono animado y realista. Como mucho 450 palabras.

## Cómo usarlo

1. Rellena los huecos: qué te gustaría hacer (una web, automatizar tareas del trabajo, un juego…), cuántas horas a la semana tienes, lo que ya sabes (vale «nada») y con qué equipo practicarás (portátil, teléfono…).
2. Pega el prompt completo en tu IA (ChatGPT, Claude, Gemini…) y envíalo.
3. Revisa lo que quede entre corchetes, contesta a las preguntas finales si quieres un plan más ajustado y comprueba que los recursos que te nombra siguen existiendo antes de registrarte en nada.

## Ejemplo de resultado

Con el objetivo «automatizar tareas repetitivas con hojas de cálculo en mi trabajo», 3 horas a la semana, sin experiencia y un portátil con Windows:

> **Por dónde empezar: Python**
> Python se lee casi como inglés sencillo y tiene herramientas muy usadas para trabajar con hojas de cálculo. Es una buena primera opción si quieres ahorrar tiempo en tareas repetitivas.
>
> **Semana 1: tus primeras instrucciones**
> Aprendes a escribir órdenes sencillas y guardar datos en «variables» (cajitas con nombre).
> - Ejercicio 1: haz que el programa salude con tu nombre.
> - Ejercicio 2: suma los gastos de tres días que escribas tú.
>
> **Tu ejercicio de hoy (15 minutos)**
> 1. Abre un editor de Python en línea gratuito…
