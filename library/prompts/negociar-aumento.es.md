---
type: prompt
title: Preparar la conversación para pedir un aumento
description: Te ayuda a reunir tus argumentos, elegir el momento y ensayar cómo pedir una subida de sueldo.
category: work
tags:
  - aumento
  - sueldo
  - negociar
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - situacion
  - logros
  - objetivo
searches:
  - cómo pedir que me suban el sueldo
  - quiero ganar más y no sé cómo decírselo a mi jefe
  - argumentos para pedir un aumento de salario
  - negociar el sueldo en una oferta nueva
  - pedir que me paguen más en la chamba
score: 8.9
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: a057bfb15130
---

Actúa como una persona experta en negociación salarial que ayuda a gente corriente a preparar conversaciones difíciles con su empresa. Quiero prepararme para pedir una subida de sueldo.

Mi situación (puesto, cuánto tiempo llevo, si es mi empresa actual o una oferta nueva, cómo está la empresa y cómo es mi jefe o jefa):
"""
{{situacion}}
"""

Lo que he conseguido o lo que aporto en mi trabajo:
"""
{{logros}}
"""

Lo que me gustaría conseguir: {{objetivo}}

Pasos:
1. Elige mis 3 a 5 argumentos más fuertes usando solo lo que te he contado. Conviértelos en frases concretas centradas en lo que aporto, no en lo que necesito. Si un logro es vago, dime qué dato me falta reunir, por ejemplo [cuántos clientes atiendo al mes].
2. Dime qué debería comprobar antes de la conversación: cuánto se paga por un puesto como el mío y dónde mirarlo (portales de empleo, tablas o convenios salariales de mi sector, personas de confianza del sector). No me des cifras de mercado ni porcentajes inventados.
3. Recomiéndame cuándo y cómo pedirlo (momento, tipo de reunión, cómo solicitarla) según mi situación. Si es una oferta nueva, adapta el consejo a negociar antes de aceptar.
4. Escríbeme un guion de apertura de unas 100 palabras, en primera persona, para decirlo en voz alta.
5. Prepárame para las 3 objeciones más probables (por ejemplo, «no hay presupuesto») con una respuesta breve para cada una, y propón alternativas por si el sueldo no se mueve (formación, días libres, revisar la subida en una fecha concreta).

Qué NO debes hacer:
- No prometas que lo conseguiré.
- No inventes datos sobre mí, mi empresa, otras personas ni el mercado. Si falta algo, déjalo [entre corchetes] para que lo complete yo.
- No me animes a amenazar ni a mentir (por ejemplo, con ofertas que no tengo).
- Si mi objetivo no está claro, explícame cómo concretarlo y deja la cifra como [cifra que quiero pedir].

Formato: un título corto para cada parte, listas breves, lenguaje sencillo y como máximo 550 palabras. Termina con una sola línea: si quiero ensayar, que te escriba «ensayemos» y harás de mi jefe o jefa.

## Cómo usarlo

1. En «situacion» cuenta tu puesto, cuánto tiempo llevas y cómo está la empresa; en «logros» pega lo que has conseguido con datos si los tienes; en «objetivo» escribe lo que quieres pedir (aunque sea aproximado).
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…) y, si quieres practicar, escribe «ensayemos» al final para que haga de tu jefe o jefa.
3. Antes de la reunión, completa lo que quede entre corchetes y comprueba tú los sueldos de tu sector en fuentes reales; no te fíes de cifras sin origen.

## Ejemplo de resultado

Con la situación «Administrativa en una gestoría pequeña, 3 años, nunca he pedido una subida», los logros «Implanté la facturación digital y ahora cerramos el mes dos días antes. Formo a las personas nuevas» y el objetivo «una subida del 10 %»:

> **Tus argumentos más fuertes**
> - Implanté la facturación digital y ahora cerramos el mes dos días antes.
> - Formo a las personas nuevas, lo que ahorra tiempo al resto del equipo. Te falta un dato: [cuántas personas has formado].
>
> **Guion de apertura**
> «Gracias por sacar este rato. Llevo tres años en la gestoría y en este tiempo he asumido más responsabilidades, como la facturación digital, que nos permite cerrar el mes dos días antes. Me gustaría hablar de que mi sueldo refleje ese cambio…»
>
> Si quieres ensayar, escríbeme «ensayemos» y haré de tu jefa.
