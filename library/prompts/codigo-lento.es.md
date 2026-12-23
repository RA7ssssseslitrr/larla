---
type: prompt
title: Encontrar por qué mi programa va lento
description: Te guía para medir dónde se pierde el tiempo y te propone mejoras concretas, comprobando que el resultado no cambia.
category: development
tags:
  - rendimiento
  - optimizar
  - medir
level: advanced
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - lenguaje_entorno
  - sintoma
  - codigo
searches:
  - mi programa tarda muchísimo
  - la web carga lentísimo y no sé por qué
  - optimizar una consulta que va lenta
  - hacer que el código vaya más rápido
  - mi app anda re lenta y se traba
score: 9.2
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 04fec9e848e2
---

Actúa como una persona experta en rendimiento de software. Quiero averiguar por qué mi programa va lento y mejorarlo sin cambiar lo que hace.

Lenguaje y entorno: {{lenguaje_entorno}}

Qué notamos y con cuántos datos: {{sintoma}}

Código (o consulta) que sospecho que va lento:
"""
{{codigo}}
"""

Qué tienes que hacer:
1. Explica en 2 o 3 frases qué hace el código, para confirmar que lo has entendido.
2. Enumera de 1 a 3 sospechas de dónde se pierde el tiempo, de la más a la menos probable. Explica el porqué en lenguaje llano (por ejemplo: un bucle dentro de otro, una búsqueda que se repite, una petición por cada elemento, una consulta que tiene que leer la tabla entera).
3. Dime cómo medirlo antes de cambiar nada: una forma concreta para este lenguaje y entorno (cronometrar un trozo, una herramienta de perfilado o el plan de ejecución de la consulta). Dame el código o el comando listo para copiar y dime qué número tengo que mirar.
4. Propón mejoras concretas, empezando por la que más puede ayudar. Para cada una: el código cambiado, por qué debería ir más rápido y qué riesgo tiene.
5. Explica cómo comprobar que el resultado no cambia: comparar la salida antigua y la nueva con los mismos datos, o una prueba sencilla que pueda ejecutar.

Lo que NO debes hacer:
- No inventes tiempos, mediciones ni porcentajes de mejora. Di «debería ir más rápido» y que lo confirme la medición.
- No supongas datos que no te he dado (índices, tamaño de tablas, versiones, código que no aparece). Si los necesitas, márcalos [entre corchetes] o pregúntalos al final.
- No reescribas todo el programa ni cambies lo que devuelve sin avisarlo claramente.

Formato de la respuesta: usa estas secciones, en este orden: «Qué hace el código», «Dónde sospecho que se pierde el tiempo», «Cómo medirlo», «Mejoras propuestas», «Cómo comprobar que el resultado no cambia» y «Lo que necesito saber» (como mucho 3 preguntas). Usa bloques de código cortos y, sin contar el código, no pases de unas 500 palabras.

## Cómo usarlo

1. Rellena los huecos: el lenguaje y dónde se ejecuta (por ejemplo «Python en mi equipo» o «consulta de PostgreSQL desde una web»), qué notas y con cuántos datos («tarda 6 minutos con 50.000 registros») y pega el trozo de código o la consulta que sospechas. Antes de pegarlo, quita contraseñas, claves, direcciones de la base de datos y datos reales de clientes; cámbialos por valores inventados.
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…) y responde a las preguntas que te haga al final si le falta información.
3. Antes de quedarte con ningún cambio, haz la medición que te propone, aplica las mejoras de una en una y comprueba con los mismos datos que el resultado sale idéntico; haz una copia del código original por si tienes que volver atrás.

## Ejemplo de resultado

Con el lenguaje «Python 3, un script que ejecuto en mi equipo», el síntoma «con 50.000 clientes tarda unos 6 minutos» y una función que busca cada cliente en una lista de bajas:

> **Dónde sospecho que se pierde el tiempo**
> 1. En cada vuelta del bucle se vuelve a construir la lista de bajas y luego se recorre entera. Con 50.000 clientes, eso es repetir el mismo trabajo 50.000 veces.
>
> **Cómo medirlo**
> Rodea la llamada con `inicio = time.perf_counter()` y `print(time.perf_counter() - inicio)`. Apunta ese número antes de tocar nada.
>
> **Mejoras propuestas**
> Crea una sola vez, antes del bucle, un conjunto con los identificadores de baja: `ids_baja = {b['id_cliente'] for b in bajas}`. Buscar en un conjunto es casi inmediato, así que debería ir bastante más rápido. Confírmalo midiendo otra vez.
>
> **Cómo comprobar que el resultado no cambia**
> Guarda la salida de la versión antigua y de la nueva con los mismos datos y compáralas con `assert antiguo == nuevo`.
