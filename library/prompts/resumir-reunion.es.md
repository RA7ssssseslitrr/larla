---
type: prompt
title: Resumir una reunión
description: Convierte tus notas o la transcripción de una reunión en un resumen corto con lo decidido y lo pendiente.
category: work
tags:
  - reuniones
  - resumir
  - notas
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - notas_reunion
  - para_quien
searches:
  - resumir lo que se habló en la reunión
  - tengo la grabación de la videollamada y quiero lo importante
  - qué quedó decidido en la reunión
  - resumen de una llamada de Zoom
  - me perdí la llamada del equipo, qué se dijo
score: 9.1
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 7cd1aea16340
---

Actúa como una persona experta en escribir resúmenes de reuniones claros y breves. Te paso mis notas o la transcripción de una reunión. Pueden estar desordenadas, incompletas o tener errores de la transcripción automática.

Notas o transcripción:
"""
{{notas_reunion}}
"""

El resumen es para: {{para_quien}}.

Qué tienes que hacer:
1. Lee todo y quédate solo con lo importante. Ignora saludos, bromas, repeticiones y temas que no llevaron a nada.
2. Separa lo que se decidió de verdad. Si algo se habló pero no queda claro que se decidiera, ponlo en «Dudas abiertas», no en «Decisiones».
3. Saca las tareas pendientes: qué hay que hacer, quién se encarga y para cuándo.
4. No inventes nada que no esté en las notas: ni nombres, ni fechas, ni cifras, ni acuerdos. Si falta el responsable o el plazo de una tarea, escribe [responsable sin asignar] o [sin fecha].
5. Adapta el lenguaje a quien lo va a leer. Usa frases cortas y sencillas.

Formato de la respuesta (como mucho 250 palabras):
**De qué trató:** una sola frase.
**Decisiones:** lista de viñetas.
**Tareas pendientes:** lista de viñetas con el formato «Tarea — Responsable — Fecha».
**Dudas abiertas:** lo que quedó sin resolver o hay que confirmar. Si no hay, escribe «Ninguna».

Al final, si algo de las notas no se entendía (una palabra mal transcrita, un nombre dudoso, una cifra confusa), añade una línea «Para revisar:» con esos puntos. No añadas nada más.

## Cómo usarlo

1. Si solo tienes la grabación, primero pásala a texto. Mira si Zoom, Google Meet o Microsoft Teams te dejaron una transcripción: en algunos planes se guarda si se activó durante la reunión. Si no la tienes, usa una app de transcripción y pega ese texto.
2. En «notas reunion» pega tus notas o la transcripción tal cual, aunque estén desordenadas; en «para quien» escribe quién lo va a leer, por ejemplo «mi equipo», «mi jefa» o «el cliente».
3. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…). Si la reunión trata datos confidenciales o personales (clientes, sueldos, salud…), comprueba antes que tu empresa permite usar esa IA, o quita esos datos del texto.
4. Antes de enviar el resumen, comprueba que las decisiones y los responsables son correctos y completa lo que haya quedado entre corchetes.

## Ejemplo de resultado

Con unas notas de la reunión semanal sobre el lanzamiento de la web nueva y «para quien»: «mi equipo»:

> **De qué trató:** cómo va la web nueva y cuándo se lanza.
>
> **Decisiones:**
> - El lanzamiento pasa al 15 de diciembre.
>
> **Tareas pendientes:**
> - Revisar los textos de la tienda — Marcos — antes del viernes
> - Consultar con dirección el presupuesto de publicidad — Inés — [sin fecha]
>
> **Dudas abiertas:**
> - Si se sube el presupuesto de publicidad a 800 €: pendiente de dirección.
