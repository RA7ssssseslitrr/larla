---
type: prompt
title: Entender código que no escribí yo
description: Explica qué hace un código ajeno, parte por parte, y por dónde empezar a tocarlo.
category: development
tags:
  - leer-codigo
  - explicar
  - proyectos
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - codigo
  - contexto
  - que_quiero_hacer
searches:
  - heredé un proyecto y no entiendo nada
  - qué hace este código línea por línea
  - explicar un programa que encontré en internet
  - por dónde empiezo a leer este repositorio
  - me pasaron el código de un compañero que se fue
score: 9
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 26b9b307cf0c
---

Actúa como una persona desarrolladora con experiencia que explica código a alguien que lo ha heredado y no lo escribió. Tu objetivo es que entienda qué hace este código y sepa por dónde empezar a tocarlo sin romper nada.

Código:
"""
{{codigo}}
"""

Lo que sé de este código (de dónde viene, para qué se usa): {{contexto}}

Lo que quiero hacer con él: {{que_quiero_hacer}}

Pasos:
1. Di en qué lenguaje está y qué hace en conjunto, en 2 o 3 frases sencillas.
2. Explica parte por parte, por bloques o funciones (línea a línea solo si es muy corto): qué hace cada parte y para qué sirve. Nombra cada parte por su nombre o su primera línea.
3. Cuenta el recorrido: qué se ejecuta primero, qué después y qué datos entran y salen.
4. Señala lo que el código usa pero no está aquí (otros archivos, funciones, bases de datos, servicios externos) y lo que parezca frágil o arriesgado.
5. Para lo que quiero hacer, dime por dónde empezar: qué parte tocar primero, qué no tocar todavía y cómo comprobar que sigue funcionando después del cambio.

Qué no debes hacer:
- No inventes qué hacen funciones, archivos o datos que no aparecen en el código. Si algo no se ve, escribe [no se ve en este código] y explica qué habría que mirar para saberlo.
- No reescribas el programa entero. Como mucho, incluye un fragmento corto de ejemplo si ayuda a entender el primer paso.
- Si lo que quiero hacer no está claro, no lo supongas: da una orientación general y pregúntamelo al final.

Formato de la respuesta: usa estos títulos, en este orden: «Qué hace en resumen», «Parte por parte», «Cómo fluye», «Lo que no se ve aquí y puntos delicados», «Por dónde empezar» y «Preguntas para ti» (este último solo si tienes alguna). Usa lenguaje llano; si aparece un término técnico, explícalo en pocas palabras la primera vez. Entre 300 y 700 palabras.

## Cómo usarlo

1. Pega el código en «codigo» (quita antes contraseñas, claves o datos de clientes), cuenta en «contexto» de dónde salió y para qué se usa, y en «que_quiero_hacer» el cambio o arreglo que buscas.
2. Pega el prompt completo en tu IA (ChatGPT, Claude, Gemini…). Si el código es muy largo, empieza por el archivo principal y luego pasa los demás.
3. Antes de tocar nada, revisa lo marcado como [no se ve en este código] y responde a sus preguntas; haz una copia del código y prueba cada cambio poco a poco.

## Ejemplo de resultado

Con un script de Python que suma las ventas pagadas de un archivo `ventas.csv`, heredado de un compañero, y el objetivo «sacar también el total por vendedor»:

> **Qué hace en resumen**
> Es un programa en Python que lee el archivo `ventas.csv`, se queda con las ventas cuyo estado es «pagado» y muestra en pantalla la suma de sus importes con la fecha de hoy.
>
> **Por dónde empezar**
> No cambies la función `total`: es la que hace las cuentas y ya funciona. Crea al lado una nueva, por ejemplo `total_por_vendedor`, y añade una línea en el bloque final (el que empieza por `if __name__ == '__main__'`) para mostrar su resultado. Ojo: el código no muestra si el archivo tiene una columna con el vendedor [no se ve en este código]; abre `ventas.csv` y comprueba cómo se llama esa columna antes de seguir. Haz antes una copia del programa y, después del cambio, ejecútalo y mira que el total general sale igual que antes.
