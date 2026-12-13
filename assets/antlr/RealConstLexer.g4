lexer grammar RealConstLexer;

CONST       : 'const' ;
F32         : 'f32' ;
F64         : 'f64' ;
IDENTIFIER  : [a-zA-Z_] [a-zA-Z_0-9]* ;
COLON       : ':' ;
ASSIGN      : '=' -> mode(NUMBER) ;
SEMICOLON   : ';' ;
SPACE       : ' ' ;
WHITESPACE  : [\t\n\u000B\u000C\r\u0085\u00A0\u1680\u2000-\u200A\u2028\u2029\u202F\u205F\u3000]+ ;
LINE_COMMENT: '//' ~[\n]* ;
INVALID     : . ;

// После '=' e10f32 — части числа, а не один IDENTIFIER.
mode NUMBER;

DIGITS      : [0-9]+ ;
EXP         : [eE] ;
DOT         : '.' ;
PLUS        : '+' ;
MINUS       : '-' ;
NUMBER_F32  : F32 -> type(F32) ;
NUMBER_F64  : F64 -> type(F64) ;
NUMBER_END  : SEMICOLON -> type(SEMICOLON), mode(DEFAULT_MODE) ;
NUMBER_SPACE: SPACE -> type(SPACE) ;
NUMBER_WHITE: WHITESPACE -> type(WHITESPACE) ;
NUMBER_COMMENT: LINE_COMMENT -> type(LINE_COMMENT) ;
NUMBER_INVALID: . -> type(INVALID) ;
