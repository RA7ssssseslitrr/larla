---
type: prompt
title: Mejorar un texto que ya has escrito
description: Pule tu texto para que suene mejor y se lea con más fluidez, sin cambiar lo que quieres decir.
category: writing
tags:
  - mejorar
  - reescribir
  - estilo
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - texto_original
  - para_que_es
  - tono
searches:
  - que mi texto suene mejor
  - pulir un escrito antes de mandarlo
  - lo escribí yo pero queda raro, ¿me lo arreglas?
  - dejar más bonito un párrafo
  - mi redacción está floja, ¿la puedes retocar?
score: 9.1
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 4393948ab5f7
---

Actúa como una persona editora con experiencia, que corrige con cuidado y respeta la forma de escribir de cada persona. Quiero mejorar un texto que ya he escrito para que suene mejor y se lea con más fluidez, pero sin cambiar lo que quiero decir.

Mi texto:
"""
{{texto_original}}
"""

Para qué es y quién lo va a leer: {{para_que_es}}
Tono que quiero: {{tono}}

Cómo tienes que hacerlo:
1. Lee el texto entero y entiende qué quiero decir antes de cambiar nada.
2. Corrige la ortografía, la puntuación y la gramática.
3. Mejora la fluidez: corta o une frases, quita repeticiones y palabras de relleno, y ordena las ideas si están desordenadas.
4. Ajusta el texto al tono que pido y a quien lo va a leer, pero conserva mi manera de expresarme: que no suene rebuscado ni a plantilla.
5. No añadas ideas, datos, cifras, fechas, nombres ni promesas que no estén en mi texto, y no quites nada importante. Si algo se puede entender de dos maneras o falta un dato, quédate con la versión más fiel y deja [entre corchetes] lo que tengo que completar yo.
6. Mantén una extensión parecida a la del original; como mucho, un poco más larga.

Formato de la respuesta:
- Primero, la versión mejorada, lista para copiar, sin comentarios en medio.
- Después, con el título «Qué he cambiado», entre 3 y 5 puntos breves que expliquen los cambios principales en lenguaje sencillo.
- Si tienes dudas sobre lo que quería decir, termina con una o dos preguntas cortas. Si no, no añadas nada más.

## Cómo usarlo

1. Pega tu texto tal cual en «texto original», cuenta en «para qué es» dónde lo vas a usar y quién lo leerá, y escribe el tono que quieres (por ejemplo «formal», «cercano» o «alegre»).
2. Copia el prompt completo y pégalo en tu IA (ChatGPT, Claude, Gemini…).
3. Lee la versión mejorada comparándola con la tuya: comprueba que dice lo mismo, completa lo que haya quedado entre corchetes y responde a las preguntas si las hay.

## Ejemplo de resultado

Con un correo a la jefa para pedir un día libre y el tono «formal pero cercano»:

> Hola, Marta:
>
> Te escribo para pedirte, si es posible, el viernes 14 libre. Tengo que hacer un trámite que solo se puede resolver ese día por la mañana.
>
> He dejado adelantado el informe, así que no debería haber problema. Si no fuera posible, lo hablamos sin inconveniente.
>
> Gracias,
> [tu nombre]
>
> **Qué he cambiado**
> - He separado la petición y el motivo en frases más cortas.
> - He quitado muletillas como «bueno» y «o sea».
> - He añadido tildes y signos de puntuación.
