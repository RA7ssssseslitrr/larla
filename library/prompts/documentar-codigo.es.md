---
type: prompt
title: Documentar mi código
description: Añade comentarios útiles y escribe un README para que otros entiendan y usen tu proyecto.
category: development
tags:
  - documentacion
  - readme
  - comentarios
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - codigo
  - que_hace
  - lectores
searches:
  - escribir el readme de mi proyecto
  - comentar mi código para que se entienda
  - explicar cómo se instala mi programa
  - documentar las funciones
  - nadie entiende mi proyecto, necesito un manual de uso
score: 9.2
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: c861687545fb
---

Actúa como una persona desarrolladora con experiencia en escribir documentación clara. Vas a documentar el código que te paso para que otras personas lo entiendan y puedan usarlo.

Código:
"""
{{codigo}}
"""

Qué hace el proyecto, en mis palabras: {{que_hace}}
Quién va a leer la documentación: {{lectores}}

Pasos:
1. Lee todo el código y entiende qué hace cada parte antes de escribir nada. Si mi descripción no coincide con lo que hace el código, guíate por el código y avísame.
2. Devuelve el código completo con comentarios añadidos, en el estilo habitual de su lenguaje: un comentario breve al principio de cada función o bloque importante (qué hace, qué recibe y qué devuelve) y comentarios en las líneas difíciles que expliquen el porqué, no lo obvio. Escribe los comentarios en español.
3. No cambies el código: ni nombres, ni lógica, ni orden. Si ves un posible error, algo confuso o algo que falta, no lo arregles: avísalo en un comentario que empiece por «REVISAR:».
4. Escribe un README en Markdown con estas secciones: nombre y descripción en dos o tres frases, Requisitos, Instalación, Cómo se usa (con un ejemplo), Configuración (solo si hace falta) y Limitaciones conocidas.
5. Adapta el vocabulario del README a los lectores indicados: si no son técnicos, explica cada paso sin dar nada por sabido.

Qué NO debes hacer:
- No inventes comandos, versiones, dependencias, nombres de archivo, direcciones web, contraseñas ni licencias que no se deduzcan del código. Si falta un dato, escribe entre corchetes lo que tengo que completar, por ejemplo [versión de Python] o [dirección del repositorio].
- No describas funciones o capacidades que no estén en el código.

Formato de la respuesta:
- «Código comentado»: el código completo en un bloque de código.
- «README»: el README completo en Markdown, de como mucho 400 palabras.
- «Dudas para ti»: como mucho 3 preguntas sobre lo que no has podido deducir del código.

## Cómo usarlo

1. Pega tu código en «codigo» (un archivo o la parte que quieras documentar), cuenta en una frase qué hace en «que_hace» y di en «lectores» quién lo va a leer: tu equipo, personas sin conocimientos técnicos, quien herede el proyecto… Antes de pegarlo, quita contraseñas, claves, direcciones de servidores y datos personales (pon en su lugar algo como CLAVE_AQUI). Si el código es de tu empresa, comprueba que puedes compartirlo con una IA externa.
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…). Si el proyecto tiene varios archivos, documenta uno cada vez.
3. Comprueba que el código comentado es idéntico al tuyo salvo los comentarios (vuelve a poner tus claves en tu copia, no en la IA), revisa los avisos «REVISAR:» y completa lo que haya quedado [entre corchetes] antes de publicar el README.

## Ejemplo de resultado

Con un script de Python que cambia el nombre de las fotos de una carpeta por su fecha, para «personas que saben poco de programación»:

> **Código comentado**
>
> ```python
> # renombrar(carpeta): recorre la carpeta y cambia el nombre de cada foto .jpg por la fecha y hora en que se modificó.
> # REVISAR: si dos fotos tienen la misma fecha y hora, el segundo cambio de nombre podría fallar o sobrescribir la primera.
> ```
>
> **README** (fragmento)
>
> ## Requisitos
> Tener instalado Python [versión de Python]. No necesita nada más.
>
> ## Cómo se usa
> Pon tus fotos en una carpeta llamada «fotos», junto al archivo, y ejecuta: `python [nombre_del_archivo].py`
