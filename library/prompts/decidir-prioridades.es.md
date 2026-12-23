---
type: prompt
title: Decidir qué hacer primero
description: Ordena una lista larga de tareas según lo urgente y lo importante, y te dice qué puedes dejar o delegar.
category: work
tags:
  - prioridades
  - tareas
  - productividad
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - lista_tareas
  - tiempo_disponible
  - situacion
searches:
  - tengo mil cosas y no sé por dónde empezar
  - qué es más urgente de mi lista
  - ordenar mis pendientes
  - qué tareas puedo dejar para más tarde
  - estoy agobiado de pendientes, qué hago antes
score: 8.6
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 061c72f52aab
---

Actúa como una persona experta en organizar el trabajo y ayudar a decidir prioridades. Te paso mi lista de tareas pendientes, tal cual la tengo apuntada, y necesito saber por dónde empezar.

Mis tareas:
"""
{{lista_tareas}}
"""

Tiempo que tengo disponible: {{tiempo_disponible}}.

Mi situación (a qué me dedico, si hay alguien que me pueda ayudar, plazos que conozco): {{situacion}}.

Qué tienes que hacer:
1. Lee la lista. Si está desordenada o hay tareas repetidas, júntalas sin cambiar lo que significan.
2. Coloca cada tarea en uno de estos cuatro grupos: «Hazlo primero» (urgente e importante), «Ponle fecha» (importante pero no urgente), «Delega o simplifica» (urgente pero poco importante), «Puedes dejarlo» (ni urgente ni importante). Al lado de cada tarea, una razón de una línea.
3. Propón un plan concreto para el tiempo que tengo: qué hago primero, qué después, sin pasarte de ese tiempo. Pon un tiempo aproximado a cada paso y aclara que es una estimación tuya.
4. En «Delega o simplifica», di en quién delegar solo si lo he mencionado en mi situación. Si no hay nadie, propón cómo hacer la tarea más rápida o más sencilla, o escribe [persona a quien delegar] si no queda claro.
5. No inventes plazos, fechas, personas ni consecuencias que no estén en mis datos. Si no sabes si una tarea es urgente, clasifícala con lo que tienes, márcala con (?) y haz la pregunta al final.

Formato de la respuesta:
- Los cuatro grupos como títulos cortos, con viñetas debajo.
- Después, «Tu plan» con una lista numerada de 5 pasos como máximo.
- Al final, «Preguntas para afinar», con 3 como máximo y solo si hacen falta.

Usa lenguaje sencillo, sin jerga de productividad, y no pases de 400 palabras.

## Cómo usarlo

1. Pega tu lista de tareas tal cual la tengas (aunque esté desordenada), escribe cuánto tiempo tienes y cuenta en una o dos frases tu situación: a qué te dedicas, si alguien puede ayudarte y los plazos que conozcas.
2. Copia el prompt completo y pégalo en tu IA (ChatGPT, Claude, Gemini…).
3. Revisa las tareas marcadas con (?) y responde a las preguntas del final para que ajuste el orden; los tiempos del plan son estimaciones, cámbialos si tú sabes que algo lleva más o menos.

## Ejemplo de resultado

Con una lista de 7 tareas de oficina, el tiempo «hoy, unas 5 horas» y la situación «administrativa en una empresa pequeña; Daniel, el compañero en prácticas, puede ayudar», este es un fragmento de la respuesta (la completa reparte las 7 tareas en los cuatro grupos y el plan cubre el resto de las 5 horas, sin pasarse):

> **Hazlo primero**
> - Informe mensual: tu jefa lo pide el viernes y es lo que más tiempo te llevará.
> - Llamar al proveedor por la factura con error: depende de otra persona, así que conviene empezar pronto. (?)
>
> **Delega o simplifica**
> - Reservar la sala del jueves: puede encargarse Daniel.
>
> **Tu plan** (los tiempos son una estimación)
> 1. Llamada al proveedor (unos 20 minutos).
> 2. Informe mensual (unas 2 horas y media).
>
> **Preguntas para afinar**
> - ¿La factura con error tiene fecha límite de pago?
