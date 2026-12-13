parser grammar RealConstParser;

options { tokenVocab=RealConstLexer; }

document
    : separators declaration (separators declaration)* separators EOF
    ;

declaration
    : CONST SPACE identifier COLON floatType ASSIGN realNumber SEMICOLON
    ;

identifier
    : IDENTIFIER | CONST | F32 | F64
    ;

floatType
    : F32 | F64
    ;

// После точки без дробных цифр недопустимы экспонента и суффикс.
realNumber
    : MINUS? DIGITS (DOT (DIGITS exponent? floatType?)?
                   | exponent floatType?
                   | floatType)
    ;

exponent
    : EXP (PLUS | MINUS)? DIGITS
    ;

separators
    : (SPACE | WHITESPACE | LINE_COMMENT)*
    ;
