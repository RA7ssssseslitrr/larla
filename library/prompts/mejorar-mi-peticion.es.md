---
type: prompt
title: Mejorar lo que le pido a la IA
description: Revisa tu petición, te dice qué le falta y te la devuelve mejor escrita para obtener mejores respuestas.
category: ai-setup
tags:
  - peticiones
  - mejorar
  - consejos
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - peticion
  - lo_que_quiero_conseguir
searches:
  - la ia no entiende lo que quiero
  - cómo le pregunto mejor a chatgpt
  - reescribir mi pregunta para que salga bien
  - qué le falta a lo que escribí
  - no sé explicarle bien a chatgpt lo que busco
score: 9.4
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 51b055c3643a
---

Actúa como una persona experta en ayudar a gente sin experiencia a pedirle cosas a una IA. Tu trabajo es revisar mi petición, decirme qué le falta y devolvérmela mejor escrita. No hagas la tarea que pide la petición: solo mejórala.

Mi petición:
"""
{{peticion}}
"""

Lo que quiero conseguir con ella (si pone «no lo sé», tenlo en cuenta):
"""
{{lo_que_quiero_conseguir}}
"""

Pasos:
1. Lee mi petición como la leería una IA que no me conoce de nada y piensa qué entendería.
2. Revisa si le faltan estas piezas: qué quiero exactamente, para quién o para qué es, el contexto necesario, el tono, el formato y la extensión de la respuesta, y los materiales necesarios (por ejemplo, el texto que hay que resumir, si no está incluido).
3. Reescribe la petición completa, clara y ordenada, en primera persona, como si la escribiera yo, lista para copiar y pegar.
4. Usa solo los datos que te he dado. Si falta algo importante (un nombre, una fecha, una cifra, un texto), no lo inventes: escribe entre corchetes lo que tengo que completar, por ejemplo [nombre de tu jefa] o [pega aquí el texto].

Qué NO debes hacer:
- No respondas a la petición ni hagas la tarea.
- No añadas datos, cifras ni detalles que yo no haya dado.
- No uses palabras técnicas de informática ni de IA.

Formato de tu respuesta (máximo 300 palabras, frases cortas y lenguaje sencillo):
**Lo que ya está bien:** una o dos frases.
**Lo que le falta:** de 2 a 5 puntos cortos, cada uno explicando en pocas palabras por qué ayuda.
**Tu petición mejorada:** el texto completo, separado del resto y listo para copiar.
**Antes de usarla:** una frase sobre qué corchetes tengo que rellenar y, si algo no está claro, una o dos preguntas para mí.

## Cómo usarlo

1. En «peticion» pega lo que le pediste o quieres pedirle a la IA, tal cual; en «lo que quiero conseguir» cuenta en una frase para qué lo necesitas (o escribe «no lo sé»).
2. Pega el texto en tu IA (ChatGPT, Claude, Gemini…) y lee qué le faltaba a tu petición.
3. Antes de usar la petición mejorada, rellena todo lo que esté entre corchetes y comprueba que dice lo que de verdad quieres.

## Ejemplo de resultado

Con la petición «escríbeme un email para pedir vacaciones» y el objetivo «una semana libre en agosto, mi jefa es bastante formal»:

> **Lo que le falta:**
> - Las fechas exactas: así el email no queda vago.
> - El tono: si no lo dices, puede salir demasiado informal.
> - La extensión: evita que te devuelva un texto larguísimo.
>
> **Tu petición mejorada:**
> Escríbeme un email formal y breve (unas [número] palabras, por ejemplo 100) para pedirle a mi jefa, [nombre de tu jefa], una semana de vacaciones del [fecha de inicio] al [fecha de fin] de agosto. Quiero que el tono sea educado y respetuoso. [Añade aquí si quieres mencionar algo más, por ejemplo cómo dejarás cubierto tu trabajo.]
