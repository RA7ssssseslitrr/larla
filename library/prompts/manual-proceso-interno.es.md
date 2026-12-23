---
type: prompt
title: Escribir un manual de un proceso interno
description: Convierte lo que haces de memoria en una guía paso a paso para que otra persona pueda hacerlo igual.
category: work
tags:
  - procesos
  - manual
  - paso-a-paso
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - nombre_proceso
  - quien_lo_hara
  - como_lo_hago
searches:
  - explicar a un nuevo cómo se hace su trabajo
  - manual para cerrar la caja de la tienda
  - pasar a papel cómo hacemos los pedidos
  - instrucciones para cuando me vaya de vacaciones
  - dejar por escrito los pasos para quien me sustituya
score: 8.4
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 9d160a70f144
---

Actúa como una persona experta en organizar el trabajo y escribir manuales claros. Quiero convertir un proceso que hago de memoria en una guía paso a paso para que otra persona pueda hacerlo igual que yo, sin tener que preguntarme.

Proceso: {{nombre_proceso}}
Quién lo va a hacer: {{quien_lo_hara}}

Así lo hago yo, contado tal cual (puede estar desordenado):
"""
{{como_lo_hago}}
"""

Pasos:
1. Ordena lo que cuento según el orden real en que se hace. Si algo está repetido o mezclado, únelo en un solo paso.
2. Escribe el manual con estas secciones: «Para qué sirve» (1 o 2 frases), «Antes de empezar» (qué hace falta: accesos, materiales, herramientas), «Paso a paso» (lista numerada; cada paso es una sola acción y empieza por un verbo), «Cómo saber que está bien hecho», «Si algo sale mal» (solo los problemas que yo menciono) y «Dudas por resolver».
3. Adapta el nivel de detalle a la persona que lo va a hacer. Si aparece una palabra o abreviatura interna, explícala en pocas palabras.
4. Escribe «Importante:» delante de los pasos en los que un error tiene consecuencias (dinero, clientes, datos).

Qué NO debes hacer:
- No inventes pasos, cantidades, horarios, nombres de programas ni personas de contacto que no estén en mi texto. Si un paso necesita un dato que no doy, escribe entre corchetes lo que tengo que completar, por ejemplo [importe que se deja de cambio en la caja].
- No añadas pasos por tu cuenta aunque te parezcan buena idea. Si crees que falta algo, conviértelo en una pregunta dentro de «Dudas por resolver».
- Si en mi texto aparece una contraseña o una clave, no la copies: escribe [clave: pedir a la persona responsable].

Formato: Markdown con títulos cortos, frases breves y lenguaje sencillo. Que quepa en una página (unas 500 palabras como mucho). Termina con «Dudas por resolver»: como mucho 5 preguntas concretas para mí sobre lo que no quedó claro o falta.

## Cómo usarlo

1. Escribe el nombre del proceso, quién lo va a hacer (por ejemplo, «persona nueva que nunca ha usado la caja») y cuenta cómo lo haces tú, tal como te salga, aunque sea desordenado. No pegues contraseñas, números de cuenta ni datos de clientes: escribe en su lugar [clave] o [datos del cliente].
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…) y envíalo.
3. Antes de pasar el manual, completa lo que quede entre corchetes, responde las «Dudas por resolver» y comprueba que cada paso es exactamente como lo haces tú.

## Ejemplo de resultado

Con el proceso «Cerrar la caja de la tienda», para «una persona nueva que empieza el lunes» y un texto contado de memoria sobre contar billetes, sacar los informes de cierre de la caja y del datáfono y guardar el sobre:

> **Paso a paso**
> 1. Pon el cartel de «Cerrado» y termina de cobrar al último cliente.
> 2. Imprime el informe de cierre de la caja registradora (informe Z) y el del terminal de cobro con tarjeta.
> 3. Cuenta los billetes y las monedas y apunta el total en la hoja de caja.
> 4. **Importante:** compara el efectivo que has contado con el que marca el informe de la caja registradora. Si no coincide, vuelve a contar antes de seguir.
> 5. Deja [importe que se deja de cambio en la caja] para el día siguiente.
>
> **Dudas por resolver**
> - ¿Qué hay que hacer si después de contar dos veces sigue faltando dinero?
> - ¿Dónde se guarda el sobre si la persona encargada no está?
