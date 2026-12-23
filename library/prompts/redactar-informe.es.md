---
type: prompt
title: Redactar un informe de trabajo
description: Ordena tus datos y notas en un informe claro, con introducción, resultados y conclusiones.
category: work
tags:
  - informe
  - redactar
  - trabajo
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - tema_informe
  - destinatario
  - datos_y_notas
searches:
  - tengo que entregar un informe a mi jefe
  - cómo estructurar un informe
  - informe mensual de mi departamento
  - pasar unos datos a un informe que se entienda
  - reporte de resultados para la gerencia
score: 9
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 3ccf80cdaf51
---

Actúa como una persona experta en redactar informes de trabajo claros y bien ordenados. Vas a convertir mis datos y notas en un informe listo para entregar.

Tema del informe: {{tema_informe}}
A quién va dirigido: {{destinatario}}

Mis datos y notas (pueden estar desordenados):
"""
{{datos_y_notas}}
"""

Pasos:
1. Lee todas las notas y agrupa la información por temas. Si hay datos repetidos o que se contradicen, no elijas uno por tu cuenta: señálalo.
2. Escribe el informe con estas tres secciones, cada una con su título:
   - Introducción: para qué es el informe, qué periodo o asunto cubre y de dónde salen los datos (entre 2 y 4 frases).
   - Resultados: los datos y hechos principales, ordenados de más a menos importante. Si hay cifras que comparar, ponlas en una tabla sencilla.
   - Conclusiones: qué significan los resultados y, solo si se deducen de mis notas, los próximos pasos o propuestas.
3. Adapta el tono y el nivel de detalle a quien va dirigido: más breve y directo para alguien con poco tiempo, más detallado para alguien que tiene que tomar decisiones con esos datos.
4. Usa frases cortas, lenguaje sencillo y nada de relleno.

Lo que NO debes hacer:
- No inventes cifras, fechas, nombres, porcentajes, causas ni objetivos que no estén en mis notas.
- Si calculas algo (un total, una diferencia), hazlo solo con los datos que te he dado.
- Si falta un dato necesario, escribe entre corchetes lo que tengo que completar, por ejemplo [ventas de septiembre].
- No añadas opiniones que no se apoyen en los datos.

Formato y extensión: entre 250 y 600 palabras, o menos si las notas no dan para más. Devuelve primero el informe completo y, al final, una lista aparte titulada «Para revisar» con los datos que faltan, las contradicciones y las dudas que tengo que aclarar antes de entregarlo (máximo 5 puntos).

## Cómo usarlo

1. Escribe el tema del informe, a quién va dirigido (por ejemplo, «mi jefa, que tiene poco tiempo») y pega tus datos y notas tal cual, aunque estén desordenados. Antes de pegarlas, quita o cambia por algo genérico los datos confidenciales (nombres de clientes, sueldos, datos personales de compañeros, información interna reservada). Si no sabes si tu empresa permite usar IA con esa información, pregúntalo antes.
2. Pega el prompt completo en tu IA (ChatGPT, Claude, Gemini…).
3. Antes de entregarlo, comprueba cada cifra con tus notas originales, completa lo que haya quedado entre corchetes y resuelve los puntos de la lista «Para revisar».

## Ejemplo de resultado

Con el tema «Informe de octubre del equipo de soporte», dirigido a «mi jefa, la directora de operaciones», y unas notas con tickets recibidos, tiempos de respuesta y quejas principales:

> **Resultados**
>
> En octubre recibimos 1.240 consultas, 135 más que en septiembre (1.105), y resolvimos 1.180.
>
> | Indicador | Septiembre | Octubre |
> |---|---|---|
> | Consultas recibidas | 1.105 | 1.240 |
> | Tiempo medio de primera respuesta | 7 h | 5 h |
>
> Las quejas más repetidas fueron los retrasos en los envíos (unas 90) y los fallos al pagar desde la aplicación (unas 60).
>
> **Para revisar**
> - Falta el número de consultas resueltas en septiembre para comparar: [resueltas en septiembre].
