---
type: prompt
title: Que la IA me pregunte antes de responder
description: Hace que la IA te haga primero las preguntas que necesita en lugar de inventarse lo que falta.
category: ai-setup
tags:
  - preguntas
  - contexto
  - mejores-respuestas
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - lo_que_necesito
  - lo_que_ya_se
searches:
  - la ia se inventa cosas porque no le di datos
  - que me pregunte lo que necesita saber
  - respuestas genéricas que no sirven para mi caso
  - hacer que chatgpt pida detalles primero
  - que chatgpt me haga una entrevista antes de contestar
score: 9.6
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: b057551f705c
---

Quiero que me ayudes con una tarea. Antes de responder, hazme las preguntas que necesites para darme una respuesta pensada para mi caso y no una genérica.

Lo que necesito:
"""
{{lo_que_necesito}}
"""

Lo que ya te puedo contar:
"""
{{lo_que_ya_se}}
"""

Cómo tienes que hacerlo:
1. Lee lo que necesito y lo que ya te he contado. Resume en una sola frase lo que has entendido que quiero.
2. Piensa qué datos te faltan para hacerlo bien. Por ejemplo: para quién es, para qué lo quiero, plazo, presupuesto, extensión, tono o lo que ya he probado. No preguntes nada que ya esté respondido arriba.
3. Hazme entre 3 y 7 preguntas, numeradas y ordenadas de la más importante a la menos importante. Cada pregunta debe ser corta y en lenguaje sencillo. Si ayuda, añade entre paréntesis un ejemplo de respuesta.
4. Si mi petición es confusa o puede significar cosas distintas, empieza por preguntarme cuál de esas opciones quiero.
5. En esta respuesta todavía NO hagas la tarea: ni borradores, ni listas de ideas, ni consejos. No supongas ni inventes datos sobre mí ni sobre mi situación.
6. Termina con una línea que me diga que puedo contestar solo a las preguntas que sepa y que lo que siga faltando lo dejarás [entre corchetes] para que lo complete yo.

Cuando te conteste, haz la tarea con mis respuestas. Si sigue faltando algo, no te lo inventes: déjalo [entre corchetes] o pregúntamelo al final.

Formato de esta primera respuesta: la frase con lo que has entendido, las preguntas numeradas y la línea final. Como mucho 200 palabras.

## Cómo usarlo

1. En «lo que necesito» escribe con tus palabras la tarea; en «lo que ya se» pon los datos que tengas o escribe «nada todavía».
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…) y responde a sus preguntas, aunque sea solo a las que sepas.
3. Cuando te dé el resultado final, revisa lo que haya quedado [entre corchetes] y complétalo antes de usarlo.

## Ejemplo de resultado

Con «Un plan de comidas para la semana» y «Somos cuatro en casa, dos son niños»:

> Entiendo que quieres un plan de comidas de siete días para una familia de cuatro con dos niños.
>
> 1. ¿Qué comidas del día quieres incluir? (solo cenas, comida y cena…)
> 2. ¿Hay alergias o alimentos que alguien no come?
> 3. ¿Cuánto tiempo puedes dedicar a cocinar cada día? (unos 30 minutos)
> 4. ¿Qué edad tienen los niños?
>
> Contesta solo a lo que sepas; lo que falte lo dejaré [entre corchetes] para que lo completes tú.
