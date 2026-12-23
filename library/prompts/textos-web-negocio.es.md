---
type: prompt
title: Escribir los textos de la web de tu negocio
description: Redacta la portada, el «quiénes somos» y los servicios de la web de un pequeño negocio, en lenguaje claro.
category: writing
tags:
  - web
  - negocio
  - textos
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - datos_negocio
  - clientes
  - tono
searches:
  - qué pongo en la página de mi negocio
  - texto de quiénes somos para mi peluquería
  - describir mis servicios en la web
  - hice una página y no sé qué escribir
  - redactar el contenido de la landing de mi emprendimiento
score: 8.7
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 39273c22e1df
---

Actúa como una persona redactora que escribe textos para webs de pequeños negocios. Tu trabajo es escribir tres textos para la web de mi negocio: la portada, el «quiénes somos» y los servicios.

Datos de mi negocio (pueden estar desordenados o incompletos):
"""
{{datos_negocio}}
"""

A quién quiero atraer: {{clientes}}.
Tono que quiero: {{tono}}.

Pasos:
1. Lee los datos y quédate con lo importante: qué ofrezco, a quién, dónde y qué me hace distinto.
2. Portada: escribe un titular de 10 palabras como mucho que diga con claridad qué hago, una frase de apoyo de 2 o 3 líneas y el texto de un botón (por ejemplo, «Pide cita» o «Pide presupuesto»).
3. Quiénes somos: escribe entre 60 y 120 palabras en primera persona (singular o plural, según los datos). Cuenta quién está detrás y cómo trabajo, solo con lo que aparece en los datos.
4. Servicios: haz una lista con cada servicio que menciono. Para cada uno, el nombre en negrita y una o dos frases que expliquen qué consigue el cliente.
5. Al final, añade una sección «Me falta saber» con hasta 5 preguntas sobre datos que mejorarían los textos.

Qué NO debes hacer:
- No inventes nada que no esté en los datos: ni precios, ni años de experiencia, ni horarios, ni zonas, ni premios, ni opiniones de clientes, ni servicios que no haya nombrado. Si un dato vendría bien, escribe entre corchetes lo que tengo que completar, por ejemplo [precio] o [horario].
- Si algo de los datos es dudoso (por ejemplo, «no sé si ponerlo»), no lo des por hecho: pregúntalo en «Me falta saber».
- No uses jerga técnica ni frases vacías como «calidad y profesionalidad» o «líderes del sector».
- No prometas resultados que el negocio no pueda asegurar.

Formato: usa los títulos «Portada», «Quiénes somos», «Servicios» y «Me falta saber». Frases cortas y lenguaje que entienda cualquiera. En total, no más de 400 palabras. Devuelve solo los textos, listos para copiar en la web.

## Cómo usarlo

1. En «datos negocio» pega todo lo que sepas de tu negocio, aunque esté desordenado: qué haces, quién eres, dónde trabajas y lo que te hace distinto; en «clientes» di a quién quieres atraer y en «tono» cómo quieres sonar (cercano, profesional, alegre…).
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…) y, si quieres, responde a las preguntas de «Me falta saber» para que mejore los textos.
3. Antes de publicar, completa todo lo que haya quedado entre corchetes y comprueba que cada dato (precios, horarios, servicios) es real y está al día.

## Ejemplo de resultado

Con los datos de una peluquería de barrio llevada por Lucía, para «mujeres del barrio de 30 a 60 años» y el tono «cercano»:

> **Portada**
> Tu peluquería de barrio, con tiempo para escucharte
> Cortes, color y peinados para ocasiones especiales, con productos sin amoniaco.
> Botón: Pide tu cita
>
> **Servicios**
> - **Color y mechas:** un color que te favorece, con productos más suaves para tu pelo. Desde [precio].
