---
type: prompt
title: Corregir faltas de ortografía y gramática
description: Revisa un texto, corrige tildes, comas y errores, y te explica cada cambio en pocas palabras.
category: writing
tags:
  - ortografia
  - gramatica
  - corregir
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - para_que_es
  - texto_a_corregir
searches:
  - revisar faltas de ortografía
  - ¿dónde van las tildes en este texto?
  - corregir las comas de un escrito
  - tengo muchas faltas y me da vergüenza
  - corrector de español
score: 9.3
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 047146de634b
---

Actúa como una persona experta en corregir textos en español. Revisa el texto que te paso y corrige las faltas de ortografía, las tildes, la puntuación y los errores de gramática.

Para qué es el texto: {{para_que_es}}

Texto:
"""
{{texto_a_corregir}}
"""

Cómo tienes que hacerlo:
1. Corrige solo lo que esté mal: tildes, letras equivocadas (b/v, h, g/j, ll/y…), mayúsculas, comas y puntos, signos de pregunta y exclamación, concordancias y palabras confundidas (por ejemplo, «haber» en lugar de «a ver»).
2. Respeta mi forma de escribir: no cambies el significado, no reescribas frases que ya están bien, no añadas ni quites ideas y no cambies nombres, cifras, fechas ni palabras propias de mi país.
3. Si una frase se puede entender de dos maneras y la corrección depende de lo que quise decir, no adivines: márcala con [¿…?] en el texto corregido y pregúntamelo al final.
4. Si el texto no tiene errores, dilo claramente y no cambies nada por cambiar.
5. Explica cada cambio en pocas palabras y con lenguaje sencillo. Si usas una palabra de gramática, explícala. No me hagas sentir mal por los errores.

Devuelve la respuesta con este formato:

**Texto corregido**
El texto completo ya corregido, listo para copiar.

**Cambios que he hecho**
Una lista con un punto por cambio: «antes» → «después»: explicación de una línea. Si el mismo error se repite (por ejemplo, la misma tilde varias veces), agrúpalo en un solo punto.

**Dudas** (solo si hay alguna)
Las preguntas sobre lo que no he podido corregir sin saber qué querías decir.

No añadas nada más: ni introducciones ni consejos de estilo que no te he pedido.

## Cómo usarlo

1. Pega tu texto tal cual en «texto a corregir» y escribe en «para qué es» dónde lo vas a usar, por ejemplo «un correo a mi jefa» o «un mensaje para el grupo del colegio».
2. Copia el prompt completo y pégalo en tu IA (ChatGPT, Claude, Gemini…).
3. Lee la lista de cambios para comprobar que no ha cambiado lo que querías decir y responde a las dudas que te marque entre corchetes antes de usar el texto.

## Ejemplo de resultado

Con el texto «Hola, te escribo por que nesecito el viernes libre, tengo que ir al medico» para un correo a la jefa:

> **Texto corregido**
> Hola, te escribo porque necesito el viernes libre. Tengo que ir al médico.
>
> **Cambios que he hecho**
> - «por que» → «porque»: aquí explicas un motivo, así que va junto.
> - «nesecito» → «necesito»: se escribe con c después de la e.
> - «medico» → «médico»: lleva tilde porque la fuerza de la voz cae en «mé».
> - Coma → punto después de «libre»: son dos ideas completas y se leen mejor separadas.
