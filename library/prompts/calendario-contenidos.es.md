---
type: prompt
title: Hacer un calendario de publicaciones
description: Organiza qué publicar cada día del mes en las redes de tu negocio, con fechas señaladas y temas variados.
category: marketing
tags:
  - calendario
  - redes-sociales
  - planificar
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - negocio
  - mes_y_pais
  - redes_y_frecuencia
  - fechas_propias
searches:
  - planificar las publicaciones del mes
  - qué subir cada día de la semana
  - calendario de redes para Navidad
  - organizar las redes del negocio sin agobiarme
  - agenda de posteos de Instagram para todo el mes
score: 8.9
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: d10fe5c71913
---

Actúa como una persona experta en redes sociales para negocios pequeños. Prepara el calendario de publicaciones de un mes para mi negocio.

Mi negocio (qué vendo y a quién):
"""
{{negocio}}
"""

Mes, año y país: {{mes_y_pais}}
Redes y cuántos días a la semana quiero publicar: {{redes_y_frecuencia}}
Fechas propias del negocio (promociones, eventos, cierres, lanzamientos): {{fechas_propias}}

Pasos:
1. Reparte las publicaciones por todo el mes respetando las redes y la frecuencia que indico. Si pido algo poco realista para un negocio pequeño (por ejemplo, todas las redes todos los días), propón una frecuencia más asumible y explica por qué en una frase.
2. Incluye mis fechas propias tal como las escribo. Añade solo las fechas señaladas de mi país que sean muy conocidas y de fecha fija (por ejemplo, Navidad o Año Nuevo). Si una fecha cambia cada año o no estás seguro de que se celebre en mi país, no la des por segura: escribe [comprobar fecha].
3. Varía los temas: producto o servicio, consejos útiles, cómo trabajamos por dentro, preguntas a los seguidores, opiniones de clientes y fechas señaladas. Como mucho, 1 de cada 3 publicaciones puede ser de venta directa.
4. Para cada publicación, escribe una idea concreta que yo pueda hacer con un teléfono, sin equipo profesional.

Qué NO debes hacer:
- No inventes precios, descuentos, productos, opiniones de clientes ni datos del negocio que no te he dado. Si hace falta uno, déjalo entre corchetes, por ejemplo [precio] o [opinión real de un cliente].
- Si falta el mes o el año exacto, no calcules los días de la semana: escribe [día] y pregúntamelo al final.

Formato de la respuesta:
- Una tabla con las columnas: Fecha | Día | Red | Tema | Idea (máximo 20 palabras) | Formato (foto, carrusel, vídeo corto, historia…).
- Una fila por publicación, en orden de fecha, cubriendo el mes completo.
- Al final, como mucho 3 preguntas o cosas que debo confirmar.

## Cómo usarlo

1. Describe tu negocio en «negocio», escribe el mes, el año y el país en «mes y país», indica tus redes y cuántos días a la semana quieres publicar, y apunta tus fechas propias (o «ninguna»).
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…) y pide cambios si alguna idea no encaja con tu negocio.
3. Antes de usar el calendario, comprueba las fechas marcadas con [comprobar fecha], que los días de la semana coincidan con tu calendario y completa lo que haya quedado entre corchetes.

## Ejemplo de resultado

Con una panadería de barrio en Valencia, «diciembre de 2026, España», «Instagram y Facebook, de lunes a viernes» y «encargos de roscón hasta el 3 de enero; cerramos el 25 de diciembre»:

> | Fecha | Día | Red | Tema | Idea | Formato |
> |---|---|---|---|---|---|
> | 1 dic | martes | Instagram | Cómo trabajamos | Así amasamos el primer roscón de la temporada, a las cinco de la mañana | Vídeo corto |
> | 2 dic | miércoles | Facebook | Venta | Abrimos encargos de roscón: precio [precio] y cómo reservar en la tienda | Foto |
> | 3 dic | jueves | Instagram | Pregunta | ¿Roscón con nata, con trufa o sin relleno? Vota en la encuesta | Historia |
> | 25 dic | viernes | Instagram y Facebook | Fecha señalada | Hoy cerramos: felicitación de Navidad de todo el equipo con delantal | Foto |
>
> Para confirmar: ¿abres el 24 de diciembre por la tarde?
