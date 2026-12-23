---
type: prompt
title: Hacer un esquema de un tema
description: Convierte un tema en un esquema o mapa conceptual con las ideas y cómo se relacionan.
category: study
tags:
  - esquema
  - mapa-conceptual
  - estudiar
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - tipo_esquema
  - nivel_estudios
  - contenido_tema
searches:
  - hacer un mapa mental de la revolución francesa
  - pasar el tema a un esquema
  - cuadro sinóptico para estudiar
  - ver cómo se conectan las ideas de un tema
  - organizador gráfico de la lección para la escuela
score: 9.1
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 3ce5a10f10a8
---

Actúa como profesor o profesora con experiencia en técnicas de estudio. Convierte este tema en un {{tipo_esquema}} claro, pensado para alguien de {{nivel_estudios}}.

Tema (pueden ser mis apuntes o solo el nombre del tema):
"""
{{contenido_tema}}
"""

Pasos:
1. Escribe arriba la idea central del tema en una sola línea.
2. Saca de 3 a 6 ideas principales y, debajo de cada una, de 2 a 4 ideas secundarias. Usa frases cortas (máximo 8 palabras), nunca párrafos.
3. Adapta la forma al tipo pedido:
   - Esquema: niveles numerados (1, 1.1, 1.2…).
   - Mapa conceptual: conceptos unidos con flechas y una palabra de enlace, por ejemplo «Crisis económica → provoca → protestas».
   - Cuadro sinóptico: ramas con sangría, de lo general a lo concreto.
   Si el tipo no está claro, usa un esquema numerado.
4. Añade una sección «Cómo se relacionan» con 3 a 5 conexiones entre ideas de ramas distintas, diciendo el tipo de relación (causa, consecuencia, ejemplo, parte de, se opone a…).
5. Termina con «Para repasar»: 3 preguntas cortas que se respondan mirando el esquema.

Qué NO debes hacer:
- Si te he pasado apuntes, usa solo lo que dicen. No añadas fechas, cifras, nombres ni datos que no estén. Si falta algo importante, escribe [falta: lo que falte].
- Si solo te he dado el nombre del tema, usa las ideas básicas y conocidas. Si no estás seguro de una fecha, cifra o nombre, no lo pongas o márcalo con [comprobar].
- Si el tema es tan vago que no sabes de qué trata, no lo inventes: pregúntame qué incluye.
- No expliques cada punto en largo: es un esquema, no un resumen.

Formato: solo el esquema y las dos secciones finales, en texto que pueda copiar en mi cuaderno. Como mucho 300 palabras.

## Cómo usarlo

1. En «contenido tema» pega tus apuntes o escribe solo el nombre del tema; en «tipo esquema» pon «esquema», «mapa conceptual» o «cuadro sinóptico», y en «nivel estudios» tu curso.
2. Pega el prompt completo en tu IA (ChatGPT, Claude, Gemini…).
3. Revisa lo marcado con [falta] o [comprobar] usando tu libro o tus apuntes antes de estudiar con el esquema.

## Ejemplo de resultado

Con el tema «Revolución francesa», el tipo «mapa conceptual» y el nivel «4.º de secundaria»:

> **Idea central:** La Revolución francesa acaba con el Antiguo Régimen en Francia.
>
> Antiguo Régimen → se basa en → sociedad de estamentos
> Sociedad de estamentos → se divide en → clero, nobleza y tercer estado
> Ilustración → difunde → ideas de libertad e igualdad
> Crisis económica → provoca → convocatoria de los Estados Generales
> Tercer estado → crea → Asamblea Nacional
> Toma de la Bastilla (1789) → inicia → revolución popular
> Asamblea Nacional → aprueba → Declaración de Derechos del Hombre
>
> **Cómo se relacionan**
> - Causa: la crisis económica aumenta el malestar del tercer estado.
> - Causa: las ideas de la Ilustración inspiran la Declaración de Derechos del Hombre.
> - Se opone a: la igualdad de la Ilustración choca con la sociedad de estamentos.
>
> **Para repasar**
> 1. ¿Qué tres estamentos había en el Antiguo Régimen?
> 2. ¿Qué provocó la convocatoria de los Estados Generales?
> 3. ¿Qué hecho de 1789 inicia la revolución popular?
