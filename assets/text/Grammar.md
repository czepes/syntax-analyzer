# 2 Разработка грамматики

Определим грамматику вещественных констант языка Rust `G[‹Def›]` в нотации Хомского с продукциями P:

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

Следуя введенному формальному определению грамматики, представим `G[‹Def›]` ее составляющими:

* `Z = ‹Def›;`
* `VT = {‘a’, ‘b’, ‘c’, ‘d’, ‘e’, …, ‘z’, ‘A’, ‘B’, ‘C’, ‘D’, ‘E’, …, ‘Z’, ‘0’, ‘1’, ‘2’, …, ‘9’, ‘ ’, ‘_’, ‘=’, ‘+’, ‘-’, ‘:’, ‘;’, ‘.’};`
* `VN = {‹Def›, ‹Space›, ‹Id›, ‹IdRem›, ‹Type›, ‹Assign›, ‹Number›, ‹AfterMinus›, ‹Int›, ‹AfterDot›, ‹Fraction›, ‹Exponent›, ‹ExpSign›, ‹ExpPower›, ‹End›}.`
