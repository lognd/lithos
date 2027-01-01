# 15.2 Lambdas

Status: current

One form: `|params| expr` or `|params| -> T { body }`. Parameter types are inferred from context when the lambda is an argument whose parameter type is known (`map`, `modify`, a `fn` parameter), else declared. A lambda is pure unless the context allows effects; `map` and pipelines demand pure, so the effect system decides.

