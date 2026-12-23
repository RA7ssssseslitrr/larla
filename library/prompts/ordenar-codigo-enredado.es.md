---
type: prompt
title: Ordenar y simplificar código enredado
description: Reorganiza un código largo o liado en partes más claras sin cambiar lo que hace.
category: development
tags:
  - refactorizar
  - codigo-limpio
  - mantenimiento
level: advanced
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - lenguaje
  - que_hace
  - codigo
searches:
  - mi código es un espagueti
  - partir una función enorme en partes
  - refactorizar sin romper nada
  - hacer mi código más fácil de mantener
  - mi código es un desmadre y da miedo tocarlo
score: 9.4
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 6a7271873121
---

Actúa como una persona experta en mantenimiento de software y refactorización. Tu trabajo es ordenar y simplificar el código que te paso sin cambiar lo que hace.

Lenguaje: {{lenguaje}}
Qué hace este código y qué no se puede tocar: {{que_hace}}

Código:
"""
{{codigo}}
"""

Pasos:
1. Lee el código entero y localiza lo que lo hace difícil de seguir: funciones demasiado largas, condiciones anidadas, código repetido, nombres poco claros y números o textos «mágicos».
2. Reorganízalo en partes pequeñas, cada una con una sola responsabilidad y un nombre que explique qué hace. Usa retornos tempranos para quitar anidamiento y agrupa lo repetido.
3. Conserva exactamente el comportamiento: mismas entradas y salidas, mismo orden de efectos (escrituras, llamadas, mensajes, errores) y mismos nombres y parámetros en todo lo que se use desde fuera. Los nombres internos sí puedes mejorarlos.
4. Si ves un posible error o un caso raro, no lo corrijas: déjalo igual y avísalo en la sección de dudas.

Qué NO debes hacer:
- No añadas librerías, funcionalidades nuevas ni optimizaciones que puedan cambiar resultados.
- No inventes funciones, variables ni módulos que no aparezcan. Si el código llama a algo que no está definido, mantén la llamada tal cual y menciónalo.
- No lo pases a otro lenguaje ni cambies de versión o de estilo de programación.
- Si una parte está incompleta o no se entiende qué hace, no lo supongas: márcala como [por confirmar] y pregúntalo al final.

Formato de la respuesta, en este orden:
1. **Problemas encontrados**: entre 3 y 6 viñetas cortas.
2. **Código ordenado**: el código completo en un único bloque, listo para sustituir al original, con comentarios breves solo donde aclaren algo.
3. **Qué he cambiado**: una viñeta por cambio, indicando de qué parte del original viene.
4. **Dudas y cosas que revisar**: posibles errores que has visto y no has tocado, partes ambiguas y qué probar para comprobar que todo sigue funcionando igual.

Escribe las explicaciones en español claro y sin rodeos. En el código, mantén los nombres en el idioma que ya usa el original.

## Cómo usarlo

1. En «lenguaje» pon el lenguaje de programación, en «que hace» explica en una o dos frases para qué sirve el código y qué partes se usan desde fuera, y en «codigo» pega el código tal cual.
2. Quita antes del código las contraseñas, las claves de API, los datos de conexión y los datos reales de clientes (pon en su lugar algo como CLAVE_AQUI). Después pega el prompt completo en tu IA (ChatGPT, Claude, Gemini…). Si el código es muy largo, pásalo por partes, una función o un archivo cada vez.
3. Antes de sustituir el original, lee la sección de dudas, resuelve lo marcado como [por confirmar] y prueba el código nuevo con los mismos datos que el antiguo para comprobar que da los mismos resultados.

## Ejemplo de resultado

Con el lenguaje «Python», la descripción «Calcula el total de pedidos con descuentos; la función procesar se usa desde otro archivo» y una función de 15 líneas con cuatro if anidados:

> **Problemas encontrados**
> - Cuatro niveles de if anidados para elegir el descuento.
> - Nombres poco claros: p, t, x.
> - Los números 0.9, 0.95, 0.97 y el límite 100 aparecen sueltos, sin explicar.
>
> **Código ordenado**
> ```python
> DESCUENTO_VIP_GRANDE = 0.9
> DESCUENTO_VIP = 0.95
> DESCUENTO_GRANDE = 0.97
> LIMITE_PEDIDO_GRANDE = 100
>
> def _importe_con_descuento(pedido):
>     importe = pedido['importe']
>     es_grande = importe > LIMITE_PEDIDO_GRANDE
>     if pedido['tipo'] == 'vip':
>         return importe * (DESCUENTO_VIP_GRANDE if es_grande else DESCUENTO_VIP)
>     return importe * DESCUENTO_GRANDE if es_grande else importe
>
> def procesar(p):
>     total = 0
>     for pedido in p:
>         if pedido['estado'] == 'ok':
>             total += _importe_con_descuento(pedido)
>     return {'total': round(total, 2), 'n': len(p)}
> ```
>
> **Qué he cambiado**
> - Los if anidados del cálculo del descuento pasan a la función _importe_con_descuento.
> - Los números sueltos pasan a constantes con nombre.
> - t y x pasan a llamarse total y pedido; p se queda igual porque procesar se usa desde fuera.
>
> **Dudas y cosas que revisar**
> - 'n' cuenta todos los pedidos, también los que no están en estado 'ok'. Lo he dejado igual; confirma si es lo que quieres.
