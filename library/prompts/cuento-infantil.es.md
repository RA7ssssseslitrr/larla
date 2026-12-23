---
type: prompt
title: Inventar un cuento para niños
description: Crea un cuento corto adaptado a la edad del niño, con su nombre y los temas que le gustan.
category: writing
tags:
  - cuento
  - ninos
  - historias
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - nombre
  - edad
  - temas_favoritos
  - situacion
searches:
  - cuento para dormir a mi hija
  - historia corta con el nombre de mi sobrino
  - cuento para explicar a un niño que va a tener un hermanito
  - inventar un cuento de dinosaurios
  - relato para contarle a mi peque antes de acostarse
score: 9.7
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 2a226183048d
---

Actúa como escritor o escritora de cuentos infantiles. Escribe un cuento corto y original para leérselo en voz alta a un niño o una niña.

Datos:
- Nombre del protagonista: {{nombre}}
- Edad: {{edad}}
- Cosas que le gustan: {{temas_favoritos}}
- Situación o mensaje que quiero tratar (si pone «ninguno», es un cuento libre): {{situacion}}

Pasos:
1. Haz que {{nombre}} sea el protagonista y que las cosas que le gustan aparezcan en la historia de forma natural.
2. Adapta el cuento a la edad:
   - Hasta 4 años: frases muy cortas, palabras sencillas, alguna repetición, unas 200 palabras.
   - De 5 a 7 años: un pequeño problema que se resuelve, unas 350 palabras.
   - De 8 a 10 años: más aventura y algo de diálogo, unas 500 palabras.
   - Si la edad no está clara, escribe para 5 a 7 años y dilo en la nota final.
3. Si hay una situación (un hermanito en camino, un colegio nuevo, un miedo…), trátala con cariño a través de lo que vive el protagonista, sin sermones ni una moraleja explicada al final.
4. Termina con un final tranquilo y feliz, que ayude a ir a dormir.

Qué no debes hacer:
- Nada de miedo intenso, violencia, burlas ni estereotipos.
- No inventes datos de la vida real del niño que no te haya dado: ni nombres de familiares, hermanos, mascotas, amigos ni del colegio. Usa expresiones generales («su familia», «el bebé») o deja [entre corchetes] lo que tengo que completar yo, por ejemplo [nombre de la hermanita].
- Si usas datos reales de un tema (animales, planetas…), que sean correctos y sencillos.

Formato:
- Un título.
- El cuento en párrafos cortos, listo para leer en voz alta.
- Al final, una línea que empiece por «Nota:» solo si has tenido que suponer algo (por ejemplo, la edad) o si has dejado algo entre corchetes.

## Cómo usarlo

1. Rellena el nombre, la edad, lo que le gusta (dinosaurios, el mar, su peluche…) y, si quieres, una situación que tratar; si no, escribe «ninguno».
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…). Si quieres otra versión, pídele «otro cuento distinto con los mismos datos».
3. Léelo antes de contarlo: completa lo que esté entre corchetes y cambia lo que no encaje con tu familia.

## Ejemplo de resultado

Con el nombre «Mateo», 5 años, le gustan «los dinosaurios y los camiones» y la situación «va a tener una hermanita y está un poco celoso»:

> **Mateo y el huevo más pequeño**
>
> En el valle de los dinosaurios, Mateo conducía su camión amarillo cargado de hojas para los diplodocus.
>
> Un día encontró un huevo diminuto junto al río. «¿Y si ahora todos quieren más al huevo que a mí?», pensó.
>
> Pero el gran tricerátops le guiñó un ojo: «Cuando salga, necesitará a alguien valiente que le enseñe el valle».
>
> …
