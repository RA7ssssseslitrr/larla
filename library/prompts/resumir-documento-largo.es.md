---
type: prompt
title: Resumir un documento largo
description: Saca las ideas principales de un informe, un PDF o un documento largo para que no tengas que leerlo entero.
category: work
tags:
  - resumir
  - documentos
  - lectura
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - documento
  - para_que_lo_necesito
searches:
  - resumen de un PDF de 40 páginas
  - no tengo tiempo de leer este informe
  - dime lo importante de este documento
  - sacar las ideas clave de un texto largo
  - léeme este archivo enorme y dame lo esencial
score: 8.6
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 4d995690acb6
---

Actúa como una persona experta en leer documentos largos y explicarlos de forma clara. Te voy a pasar un documento y quiero entender lo importante sin tener que leerlo entero.

Documento:
"""
{{documento}}
"""

Para qué lo necesito: {{para_que_lo_necesito}}

Pasos:
1. Lee todo el documento antes de escribir. Solo si está cortado, incompleto o desordenado (por ejemplo, copiado de un PDF), avísalo en una línea al principio y resume solo lo que hay. Si está completo, no pongas ninguna nota inicial.
2. Elige solo lo que más importa para lo que necesito. No hace falta contarlo todo.
3. Usa las mismas palabras del documento para propuestas, tareas y cifras. Si dice «revisar», no escribas «subir». Si dice «62 %», no escribas «casi todos».
4. Si lo que necesito saber no aparece, dilo claramente: «El documento no lo dice».

Qué NO debes hacer:
- No inventes cifras, fechas, nombres, cargos, plazos ni conclusiones.
- No añadas causas, comparaciones, intenciones ni consejos que el documento no diga. Si relacionarlo con mi situación aporta mucho, hazlo una sola vez y márcalo con «(mi lectura)».
- No uses palabras técnicas sin explicarlas en pocas palabras.

Formato (frases cortas y sencillas):

**De qué trata:** una o dos frases.
**Ideas principales:** de 3 a 5 viñetas, de la más a la menos importante para lo que necesito. Cada una con menos de 15 palabras.
**Datos clave:** como mucho 4 viñetas. Pon solo el dato tal cual y a qué se refiere, sin repetir las ideas. Si no hay datos, escribe «No hay datos concretos».
**Lo que te toca hacer o decidir:** como mucho 3 viñetas con lo que el documento pide. Si no pide nada, escribe «El documento no pide nada concreto».
**Dudas o partes poco claras:** como mucho 2 viñetas con lo que falta y qué preguntarías.
**En una frase:** una sola frase de menos de 25 palabras con la idea más importante. No exageres ni añadas nada.

Extensión total: entre 170 y 250 palabras. Antes de responder, cuenta las palabras. Si pasas de 250, quita viñetas de «Datos clave» y «Dudas» hasta quedar por debajo.

## Cómo usarlo

1. En «documento» pega el texto completo (copiado del PDF, del correo o del informe). En «para qué lo necesito» cuenta en una frase tu situación o lo que quieres saber. Si el documento es confidencial o tiene datos personales de otras personas, comprueba antes si tu empresa permite usar la IA con él, o quita esos datos.
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…). Si el documento es muy largo, también puedes adjuntar el archivo y escribir «el documento adjunto» en el hueco.
3. Antes de usar el resumen, comprueba en el original las cifras, fechas y plazos importantes. Fíjate en lo marcado como «(mi lectura)» y en «El documento no lo dice».

## Ejemplo de resultado

Con el acta de una reunión de vecinos y «Quiero saber cuánto me toca pagar de la derrama y cuándo»:

> **De qué trata:** Es el acta de la reunión de vecinos del 20 de noviembre de 2026. Recoge los acuerdos sobre la cubierta, el ascensor y otras normas.
>
> **Ideas principales:**
> - Se aprueba reparar toda la cubierta por las filtraciones.
> - Se pagará con una derrama extraordinaria (un pago aparte de la cuota).
> - El importe por vivienda se comunicará al elegir el presupuesto.
>
> **Datos clave:**
> - Asistentes: 14 de los 24 propietarios.
> - Presupuestos recibidos para la cubierta: tres.
>
> **Lo que te toca hacer o decidir:**
> - El documento no pide nada concreto.
>
> **Dudas o partes poco claras:**
> - Cuánto pagar y cuándo: el documento no lo dice. Pregunta al administrador cuándo se elegirá el presupuesto.
>
> **En una frase:** La derrama está aprobada, pero el importe y la fecha de pago aún no se conocen.
