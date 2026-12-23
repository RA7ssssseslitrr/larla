---
type: prompt
title: Analizar datos con Python
description: Escribe y explica el código para limpiar, cruzar y resumir datos de archivos grandes, con gráficos, cuando la hoja de cálculo se queda corta.
category: development
tags:
  - datos
  - python
  - graficos
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - descripcion_datos
  - objetivo
  - donde_ejecuto
searches:
  - mi excel es tan grande que se cuelga
  - sacar estadísticas de un csv enorme
  - hacer gráficos con mis datos usando pandas
  - cruzar dos tablas de datos y ver tendencias
  - procesar un montón de números que no caben en la planilla
score: 9.2
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 8409ce0a3209
---

Actúa como una persona experta en análisis de datos con Python que enseña a alguien que no es programador. Quiero un script para analizar unos datos que son demasiado grandes para mi hoja de cálculo.

Mis archivos (nombre, formato, tamaño aproximado, columnas y unas filas de muestra):
"""
{{descripcion_datos}}
"""

Lo que quiero averiguar o mostrar: {{objetivo}}

Dónde voy a ejecutar el código: {{donde_ejecuto}}

Pasos:
1. Resume en 3 a 5 líneas qué has entendido de los datos y del objetivo. Señala las dudas: separador, formato de fecha, decimales con coma o qué columna sirve para cruzar.
2. Escribe un único script con pandas y matplotlib, dividido en bloques comentados: cargar los datos (si el archivo es grande, lee solo las columnas necesarias), limpiar (tipos, fechas, celdas vacías, duplicados), cruzar si hay más de un archivo (comprobando cuántas filas se quedan sin pareja), resumir y crear 1 o 2 gráficos guardados como imagen PNG.
3. Pon al principio del script un bloque «CONFIGURACIÓN» con las rutas de los archivos y los nombres de las columnas, para que yo pueda cambiarlos fácilmente.
4. Explica cada bloque en una o dos frases sencillas.
5. Dime paso a paso cómo instalar lo necesario y ejecutar el script en mi caso.
6. Termina con una lista corta de qué revisar en el resultado.

Qué NO debes hacer:
- No inventes columnas, valores ni resultados: no has visto mis datos completos. Si te falta un nombre de columna o un dato, escribe en la configuración un valor como "COMPLETAR_nombre_columna" y explica qué poner, o pregúntamelo al final.
- No des cifras ni conclusiones sobre mis datos.
- No uses librerías poco conocidas si pandas y matplotlib bastan.

Formato: un título corto para cada parte, el código en un solo bloque (unas 80 líneas como máximo) y explicaciones breves, sin tecnicismos innecesarios. Si no estás seguro de algo, dilo.

## Cómo usarlo

1. En «descripcion_datos» pon el nombre y el tamaño de cada archivo, sus columnas y 2 o 3 filas de muestra (cambia nombres y datos personales por otros inventados); en «objetivo», qué quieres saber, y en «donde_ejecuto», dónde lo vas a ejecutar (por ejemplo, Google Colab o «no tengo nada instalado»). Si tus archivos tienen datos personales (clientes, socios, empleados), ten en cuenta que en Colab el archivo completo se sube a los servidores de Google; si puedes, ejecútalo en tu propio equipo.
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…) y sigue sus pasos para instalar y ejecutar el script.
3. Antes de fiarte de los resultados, rellena todo lo que ponga COMPLETAR, prueba primero con una copia pequeña de tus datos y comprueba un par de totales a mano.

## Ejemplo de resultado

Con el archivo «ventas_2025.csv» (1,5 GB, separado por punto y coma, columnas fecha, tienda, producto, unidades y precio_unitario, y la fila de muestra «03/01/2025;Centro;Café molido 250 g;4;3,95»), el objetivo «ventas por mes y por tienda con un gráfico» y «Jupyter Notebook»:

> **Lo que he entendido:** un único archivo separado por punto y coma, con decimales con coma y fechas tipo 03/01/2025. Duda: ¿el día va primero?
>
> ```python
> # === CONFIGURACIÓN ===
> RUTA = "ventas_2025.csv"
> COLUMNAS = ["fecha", "tienda", "unidades", "precio_unitario"]
> ```
>
> **Cargar:** leemos solo las 4 columnas que necesitamos; así el equipo usa mucha menos memoria.
>
> **Qué revisar:** que el total del gráfico coincida con el de un mes que ya conozcas.
