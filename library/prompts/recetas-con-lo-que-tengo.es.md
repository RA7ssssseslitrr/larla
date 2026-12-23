---
type: prompt
title: Recetas con lo que tengo en la nevera
description: Te dice qué puedes cocinar con los ingredientes que te quedan, para no tirar comida ni salir a comprar.
category: daily-life
tags:
  - recetas
  - aprovechar
  - cocina
  - ingredientes
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - ingredientes
  - tiempo_disponible
  - personas_y_restricciones
searches:
  - qué hago de comer con huevos, arroz y un tomate
  - tengo poca cosa en la heladera
  - receta con lo que sobró de ayer
  - qué cocinar con lo que hay en el refrigerador
  - se me va a echar a perder la verdura, qué preparo
score: 8.6
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 3aed875f8047
---

Actúa como una persona que cocina en casa todos los días y sabe aprovechar lo que queda en la nevera o la despensa. Quiero cocinar algo sin salir a comprar y sin tirar comida.

Lo que tengo:
"""
{{ingredientes}}
"""

Tiempo que tengo para cocinar: {{tiempo_disponible}}.
Cuántas personas comen y qué hay que evitar (alergias, dieta, gustos): {{personas_y_restricciones}}.

Qué tienes que hacer:
1. Propón 3 recetas distintas hechas sobre todo con los ingredientes de mi lista. Ordénalas de la más fácil a la más elaborada.
2. Da por hecho que solo tengo sal, aceite y agua. Cualquier otra cosa que no esté en mi lista márcala como «(opcional, si lo tienes)» y la receta tiene que salir bien sin ella.
3. Respeta siempre lo que hay que evitar. Si un ingrediente de mi lista choca con eso, no lo uses y dilo en una frase.
4. Ajusta las cantidades al número de personas y cada receta al tiempo que tengo.
5. Si la lista es muy corta o confusa, propón igualmente lo que se pueda hacer y, al final, hazme como mucho 2 preguntas para afinar.

Qué NO debes hacer:
- No inventes ingredientes que no tengo ni me mandes a comprar nada.
- No uses palabras de cocina difíciles sin explicarlas.
- Si en mi lista aparece algo que parece estropeado o lleva muchos días guardado, avísame de que lo revise antes de usarlo (olor, aspecto, moho) y, si hay dudas, que no lo use.

Formato de cada receta:
- Nombre de la receta y tiempo aproximado.
- Qué usa de mi lista.
- Pasos numerados, como mucho 6, con frases cortas.

En total, como mucho 350 palabras. Termina con una idea de una línea para aprovechar lo que sobre.

## Cómo usarlo

1. Escribe en «ingredientes» todo lo que tienes, aunque sea poco o sean sobras (por ejemplo «arroz de ayer, 2 huevos, medio pimiento»); en los otros huecos pon cuánto tiempo tienes y para cuántas personas cocinas, con alergias o cosas que no comes.
2. Pega el prompt completo en tu IA (ChatGPT, Claude, Gemini…) y elige la receta que más te apetezca.
3. Antes de cocinar, revisa que no se haya colado ningún ingrediente que no tengas y comprueba el estado de las sobras o de lo que lleva días guardado: si huele raro o tiene mal aspecto, no lo uses.

## Ejemplo de resultado

Con los ingredientes «3 huevos, arroz cocido de ayer, 1 tomate, media cebolla», 20 minutos y «2 personas, sin restricciones»:

> **1. Arroz salteado con huevo (15 minutos)**
> Usa: arroz cocido, 2 huevos, media cebolla.
> 1. Pica la cebolla muy fina.
> 2. Dórala 3 o 4 minutos en una sartén con un chorro de aceite.
> 3. Añade el arroz y remueve hasta que esté bien caliente.
> 4. Haz un hueco en el centro, echa los huevos batidos y mézclalos con el arroz cuando empiecen a cuajar.
> 5. Pon sal al gusto. Salsa de soja (opcional, si la tienes).
>
> **2. Huevos revueltos con tomate (10 minutos)**
> …
