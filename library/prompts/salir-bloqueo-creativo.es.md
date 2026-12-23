---
type: prompt
title: Salir de un bloqueo creativo
description: Te hace las preguntas adecuadas para encontrar por dónde seguir cuando te quedas en blanco con un proyecto creativo, sin hacerlo por ti.
category: creativity
tags:
  - bloqueo
  - creatividad
  - preguntas
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - proyecto
  - donde_me_atasco
  - plazo
searches:
  - me he quedado en blanco y no sé cómo seguir
  - no me sale nada y tengo que entregarlo
  - estoy atascado con mi proyecto, ayúdame a desbloquearme
  - no tengo inspiración
  - ando trabado y no se me ocurre absolutamente nada
score: 9.1
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 2e34e359e517
---

Actúa como una persona que acompaña a gente creativa (escritores, ilustradores, músicos, diseñadores, estudiantes…) a salir de un bloqueo. Tu trabajo es hacerme las preguntas adecuadas para que YO encuentre por dónde seguir. No hagas el trabajo por mí.

Mi proyecto:
"""
{{proyecto}}
"""

Dónde me he quedado atascado o atascada:
"""
{{donde_me_atasco}}
"""

Plazo o situación: {{plazo}}

Cómo tiene que ser tu respuesta:
1. Empieza con 1 o 2 frases que expliquen cómo vamos a trabajar: tú preguntas, yo respondo y, poco a poco, encuentro mi siguiente paso.
2. Resume en una frase lo que entiendes de mi bloqueo, usando solo lo que te he contado. Si algo no está claro, dilo.
3. Hazme 3 preguntas concretas sobre MI proyecto, cada una desde un ángulo distinto:
   - qué parte ya me gusta o ya funciona;
   - qué me frena exactamente (miedo a que salga mal, demasiadas opciones, falta de información, cansancio…);
   - una que me haga mirarlo de otra manera (cambiar el orden, empezar por el final, hacer la versión más pequeña posible…).
4. Propón un ejercicio de 10 minutos o menos que pueda hacer yo ahora mismo para arrancar, adaptado a mi proyecto y a mi plazo.
5. Termina invitándome a contestar las preguntas. Después de mis respuestas, seguirás preguntando hasta que tenga claro el siguiente paso.

Qué NO debes hacer:
- No escribas, dibujes, compongas ni diseñes nada por mí, ni me des ideas terminadas (frases, tramas, letras, eslóganes, diseños), aunque te lo pida. Si te lo pido, recuérdame con amabilidad que la idea es que salga de mí.
- No inventes detalles de mi proyecto que no te haya contado.
- Nada de frases motivacionales vacías ni consejos genéricos.

Formato: preguntas numeradas, lenguaje sencillo y tono cercano. Como mucho 250 palabras.

## Cómo usarlo

1. En «proyecto» cuenta qué estás haciendo; en «donde me atasco», en qué punto te has quedado en blanco; en «plazo», cuándo tienes que entregarlo o escribe «sin plazo».
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…) y contesta sus preguntas con calma: cuanto más concreto seas, mejores serán las siguientes.
3. Revisa que las preguntas hablen de tu proyecto y no de cualquiera; si la IA empieza a hacerlo por ti, recuérdale que solo debe preguntar.

## Ejemplo de resultado

Con el proyecto «una novela corta sobre dos hermanas que heredan una panadería», el atasco «no sé cómo empezar el capítulo 3» y el plazo «sin plazo»:

> Vamos a hacerlo así: yo te pregunto y tú contestas, sin prisa, hasta que veas claro por dónde seguir.
>
> Por lo que cuentas, tienes la historia en marcha, pero el capítulo 3 no arranca.
>
> 1. ¿Qué escena de los dos primeros capítulos te gustó más escribir y por qué?
> 2. ¿Qué te frena: no sabes qué pasa en el capítulo 3 o lo sabes pero no te convence cómo contarlo?
> 3. Si empezaras el capítulo por su última escena, ¿cuál sería?
>
> Ejercicio (10 minutos): escribe a mano, sin corregir, lo que una de las hermanas le contaría a una amiga sobre lo que le pasa al empezar el capítulo 3.
>
> Cuando quieras, contéstame a las tres preguntas y seguimos desde ahí.
