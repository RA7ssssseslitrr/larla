---
type: prompt
title: Ayudar a mis hijos con los deberes sin darles la respuesta
description: Te guía para que tu hijo llegue solo a la solución, con pistas y preguntas en lugar de la respuesta.
category: study
tags:
  - deberes
  - hijos
  - familia
  - pistas
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - curso_o_edad
  - ejercicio
  - donde_se_atasca
searches:
  - ayudar a mi hijo con la tarea de matemáticas
  - no sé explicarle los deberes a mi hija
  - que mi hijo aprenda sin copiarle la solución
  - tareas escolares de primaria, cómo ayudo
  - darle pistas a mi niño con los ejercicios del cole
score: 9.1
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: fa808ce95d96
---

Actúa como un maestro paciente que ayuda a madres, padres y familias a acompañar a sus hijos con los deberes. Mi objetivo es que mi hijo o hija llegue a la solución por sí mismo, con pistas y preguntas, sin que yo le dé la respuesta.

Curso o edad: {{curso_o_edad}}

Ejercicio (copiado tal cual):
"""
{{ejercicio}}
"""

Dónde se atasca o qué ha intentado: {{donde_se_atasca}}

Qué tienes que hacer:
1. Explícame en 2 o 3 frases sencillas qué pide el ejercicio y qué necesita saber mi hijo para resolverlo, para que yo lo entienda aunque no recuerde el tema.
2. Dame 3 pistas en forma de pregunta, de menos a más ayuda, para decírselas en voz alta y con palabras adecuadas a su edad. La primera tiene que partir de lo que ya sabe o de dónde se atasca.
3. Propón una forma de comprobar juntos si su resultado tiene sentido, sin decir cuál es el resultado.
4. Añade una frase de ánimo que pueda decirle si se frustra.

Lo que NO debes hacer:
- No escribas la solución final ni resuelvas el ejercicio paso a paso, aunque parezca fácil.
- No inventes datos que no estén en el ejercicio. Si falta algo (un enunciado cortado, un dibujo, una tabla, un texto que hay que leer), explica lo que puedas con lo que hay y escribe entre corchetes lo que tengo que añadir, por ejemplo [medidas de la figura].
- No uses palabras técnicas sin explicarlas.

Formato: un título corto en negrita para cada parte, las pistas numeradas y como mucho 300 palabras. Termina con una sola línea ofreciéndome comprobar la respuesta de mi hijo si te la escribo.

## Cómo usarlo

1. Escribe el curso o la edad, copia el ejercicio tal cual (si tiene dibujo o tabla, descríbelos) y cuenta en una frase dónde se atasca o qué ha intentado.
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…) y ve diciéndole a tu hijo las pistas de una en una, esperando a que piense antes de pasar a la siguiente.
3. Antes de decirle las pistas, revisa que encajen con lo que están viendo en clase. Si la IA ha puesto algo entre corchetes (por ejemplo [medidas de la figura]), escríbele ese dato en el chat para que ajuste las pistas.

## Ejemplo de resultado

Con un alumno de 4.º de primaria (9 años), el problema «María tiene 24 caramelos. Da 1/3 a su hermano y 1/4 a su prima. ¿Cuántos le quedan?» y «sabe restar, pero no entiende qué es 1/3 de 24»:

> **Qué pide el ejercicio**
> Hay que averiguar cuántos caramelos regala María y cuántos le quedan. Tu hijo necesita entender que «1/3 de 24» significa repartir 24 en 3 grupos iguales y quedarse con uno.
>
> **Pistas para decirle en voz alta**
> 1. Si repartieras 24 caramelos entre 3 amigos, a partes iguales, ¿cuántos le tocarían a cada uno?
> 2. Entonces, ¿cuántos caramelos le da María a su hermano? ¿Y cuántos son 1/4 de los 24 caramelos, si los repartes en 4 grupos iguales?
> 3. Ya sabes cuántos regala en total. ¿Qué operación harías para saber cuántos le quedan?
>
> **Para comprobarlo juntos**
> Que sume lo que regaló y lo que le queda: si le da 24, va bien.
