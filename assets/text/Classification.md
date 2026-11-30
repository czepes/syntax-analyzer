# 3 Классификация грамматики

Согласно классификации Хомского, грамматика `G[‹Def›]` является автоматной.

Правила (1)-(15) относятся к классу праворекурсивных продукций (`A → aB | a | ε`):

1. `‹Def› → ‘const’‹Space›`
2. `‹Space› → ‘ ’‹Id›`
3. `‹Id› → ‘_’‹IdRem› | ‹Letter›‹IdRem›`
4. `‹IdRem› → ‘_’‹IdRem› | ‹Letter›‹IdRem› | ‹Digit›‹IdRem› | ‘:’‹Type›`
5. `‹Type› → ‘f32’‹Assign› | ‘f64’‹Assign›`
6. `‹Assign› → ‘=’‹Number›`
7. `‹Number› → ‘-’‹AfterMinus› | ‹Digit›‹Int›`
8. `‹AfterMinus› → ‹Digit›‹Int›`
9. `‹Int› → ‹Digit›‹Int› | ‘.’‹AfterDot› | ‹Exp›‹Exponent› | ‘f32’‹End› | ‘f64’‹End›`
10. `‹AfterDot› → ‹Digit›‹Fraction› | ‹End›`
11. `‹Fraction› → ‹Digit›‹Fraction› | ‹Exp›‹Exponent› | ‘f32’‹End› | ‘f64’‹End› | ‹End›`
12. `‹Exponent› → ‘+’‹ExpSign› | ‘-’‹ExpSign› | ‹Digit›‹ExpPower›`
13. `‹ExpSign› → ‹Digit›‹ExpPower›`
14. `‹ExpPower› → ‹Digit›‹ExpPower› | ‘f32’‹End› | ‘f64’‹End› | ‹End›`
15. `‹End› → ‘;’`

* `‹Digit› → ‘0’ | ‘1’ | ‘2’ | ‘3’ | ‘4’ | ‘5’ | ‘6’ | ‘7’ | ‘8’ | ‘9’`
* `‹Letter› → ‘a’ | ‘b’ | ‘c’ | ... | ‘z’ | ‘A’ | ‘B’ | ‘C’ | ... | ‘Z’`
* `‹Exp› → ‘e’ | ‘E’`

Таким образом данная грамматика является полностью автоматной.
