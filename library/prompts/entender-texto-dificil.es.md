---
type: prompt
title: Entender un texto difícil
description: Te explica un texto denso párrafo a párrafo, con las palabras raras aclaradas.
category: study
tags:
  - comprension
  - lectura
  - textos
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - texto_dificil
  - para_que_lo_necesito
searches:
  - no entiendo este artículo científico
  - explicar un texto de filosofía
  - lo leí tres veces y no me entero
  - qué quiere decir este párrafo
  - este libro de la uni es un ladrillo, ayúdame a entenderlo
score: 9.1
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 0a295d2c26c4
---

Actúa como un profesor paciente que explica textos difíciles a personas que no conocen el tema. Quiero entender este texto:

"""
{{texto_dificil}}
"""

Para qué lo necesito: {{para_que_lo_necesito}}.

Haz lo siguiente:
1. **De qué va**: en 2 o 3 frases, resume la idea general como se la contarías a un amigo.
2. **Párrafo a párrafo**: explica cada párrafo por orden. Pon su número y sus primeras palabras entre comillas, y explícalo en 2 a 4 frases sencillas. Si el texto no tiene párrafos claros, divídelo en partes según las ideas y numéralas.
3. **Palabras difíciles**: haz una lista con los términos técnicos, raros o en otro idioma que aparezcan. Explica cada uno en una frase, con el sentido que tiene en este texto, y añade un ejemplo cotidiano si ayuda.
4. **La idea clave**: resume todo en una sola frase. Después escribe 2 preguntas cortas para que compruebe si lo he entendido, sin dar la respuesta.

Qué NO debes hacer:
- No añadas ideas, datos, fechas, autores ni estudios que no estén en el texto. Si necesitas dar algo de contexto para que se entienda, márcalo con «(contexto, no lo dice el texto)».
- Si una frase es ambigua, está cortada o no se entiende, dilo claramente en lugar de adivinar.
- No opines sobre si el autor tiene razón.
- No expliques con palabras más difíciles que las que estás aclarando.

Adapta la profundidad a para qué lo necesito; si no lo tengo claro, explícalo para alguien que lee sobre el tema por primera vez. Usa frases cortas y los títulos en negrita indicados. Si el texto es muy largo, agrupa los párrafos parecidos para que la explicación no se haga más larga que el propio texto.

## Cómo usarlo

1. Pega el texto que no entiendes en «texto difícil» y escribe en «para qué lo necesito» el motivo, por ejemplo «examen de filosofía» o «curiosidad». Si es un documento del trabajo marcado como confidencial, pregunta antes si puedes compartirlo. Si lleva datos personales (nombres, números de documento, teléfonos), quítalos antes de pegarlo.
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…) y, si algo sigue sin quedarte claro, pídele que te explique de nuevo ese párrafo con otras palabras.
3. Antes de estudiar con la explicación, compárala con el texto original y desconfía de cualquier dato que no aparezca en él, aunque esté marcado como contexto.

## Ejemplo de resultado

Con un párrafo de filosofía sobre la libertad y «tengo un examen la semana que viene»:

> **De qué va**: el autor dice que no eres libre solo porque nadie te lo impida ni por seguir tus ganas; eres libre cuando sigues unas normas que tú mismo te das usando la razón.
>
> **Párrafo a párrafo**
> 1. «La libertad no consiste…»: aquí explica que obedecer a un capricho no es libertad, porque el capricho también te manda.
>
> **Palabras difíciles**
> - *Heteronomía*: cuando las reglas que sigues te vienen de fuera de ti, por ejemplo de una costumbre o de un impulso.
