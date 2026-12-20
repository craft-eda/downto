-- Package STANDARD for the VHDL-2008 profile of downto.
--
-- Written for the downto project from the facts of IEEE Std 1076-2008,
-- clause 16.3. See PROVENANCE.md in the crate root.
--
-- Implicit declarations. The analyser derives the following from the
-- type declarations below and they are deliberately not written out:
--   * the predefined operators of 9.2 and the predefined operations of
--     5.2.6, 5.3.2.4, 5.4 and 5.5.2 for every scalar, array and file type
--     (relational operators, logical and reduction operators, "??" for
--     BIT and BOOLEAN, shift and concatenation operators, arithmetic
--     operators, MINIMUM, MAXIMUM, TO_STRING and its REAL and TIME
--     variants, RISING_EDGE and FALLING_EDGE for BIT and BOOLEAN,
--     TO_BSTRING, TO_BINARY_STRING, TO_OSTRING, TO_OCTAL_STRING,
--     TO_HSTRING and TO_HEX_STRING for BIT_VECTOR);
--   * the anonymous types universal_integer and universal_real and their
--     operators (5.2.3.1, 5.2.5.1, 9.2), and the mixed physical and
--     universal operators, which are built into the analyser.
--
-- Implementation-defined values (5.2.3.1, 5.2.4.1, 5.2.5.1): INTEGER is
-- 32-bit two's complement, REAL is IEEE 754 binary64 and TIME is a
-- 64-bit count of femtoseconds.
--
-- NOW has no VHDL body. The FOREIGN attribute at the end of the package
-- marks it for an intrinsic implementation.

package STANDARD is

  type BOOLEAN is (FALSE, TRUE);

  type BIT is ('0', '1');

  -- The 256 characters of ISO/IEC 8859-1, in position order. Positions
  -- 0 to 31, 127 and 128 to 159 are control characters named by
  -- identifiers; position 160 is the no-break space and 173 the soft
  -- hyphen, both written as character literals.
  type CHARACTER is (
    NUL, SOH, STX, ETX, EOT, ENQ, ACK, BEL,                 -- 0..7
    BS, HT, LF, VT, FF, CR, SO, SI,                         -- 8..15
    DLE, DC1, DC2, DC3, DC4, NAK, SYN, ETB,                 -- 16..23
    CAN, EM, SUB, ESC, FSP, GSP, RSP, USP,                  -- 24..31
    ' ', '!', '"', '#', '$', '%', '&', ''',                 -- 32..39
    '(', ')', '*', '+', ',', '-', '.', '/',                 -- 40..47
    '0', '1', '2', '3', '4', '5', '6', '7',                 -- 48..55
    '8', '9', ':', ';', '<', '=', '>', '?',                 -- 56..63
    '@', 'A', 'B', 'C', 'D', 'E', 'F', 'G',                 -- 64..71
    'H', 'I', 'J', 'K', 'L', 'M', 'N', 'O',                 -- 72..79
    'P', 'Q', 'R', 'S', 'T', 'U', 'V', 'W',                 -- 80..87
    'X', 'Y', 'Z', '[', '\', ']', '^', '_',                 -- 88..95
    '`', 'a', 'b', 'c', 'd', 'e', 'f', 'g',                 -- 96..103
    'h', 'i', 'j', 'k', 'l', 'm', 'n', 'o',                 -- 104..111
    'p', 'q', 'r', 's', 't', 'u', 'v', 'w',                 -- 112..119
    'x', 'y', 'z', '{', '|', '}', '~', DEL,                 -- 120..127
    C128, C129, C130, C131, C132, C133, C134, C135,         -- 128..135
    C136, C137, C138, C139, C140, C141, C142, C143,         -- 136..143
    C144, C145, C146, C147, C148, C149, C150, C151,         -- 144..151
    C152, C153, C154, C155, C156, C157, C158, C159,         -- 152..159
    ' ', '¡', '¢', '£', '¤', '¥', '¦', '§',                 -- 160..167
    '¨', '©', 'ª', '«', '¬', '­', '®', '¯',                 -- 168..175
    '°', '±', '²', '³', '´', 'µ', '¶', '·',                 -- 176..183
    '¸', '¹', 'º', '»', '¼', '½', '¾', '¿',                 -- 184..191
    'À', 'Á', 'Â', 'Ã', 'Ä', 'Å', 'Æ', 'Ç',                 -- 192..199
    'È', 'É', 'Ê', 'Ë', 'Ì', 'Í', 'Î', 'Ï',                 -- 200..207
    'Ð', 'Ñ', 'Ò', 'Ó', 'Ô', 'Õ', 'Ö', '×',                 -- 208..215
    'Ø', 'Ù', 'Ú', 'Û', 'Ü', 'Ý', 'Þ', 'ß',                 -- 216..223
    'à', 'á', 'â', 'ã', 'ä', 'å', 'æ', 'ç',                 -- 224..231
    'è', 'é', 'ê', 'ë', 'ì', 'í', 'î', 'ï',                 -- 232..239
    'ð', 'ñ', 'ò', 'ó', 'ô', 'õ', 'ö', '÷',                 -- 240..247
    'ø', 'ù', 'ú', 'û', 'ü', 'ý', 'þ', 'ÿ'                  -- 248..255
  );

  type SEVERITY_LEVEL is (NOTE, WARNING, ERROR, FAILURE);

  -- type universal_integer is range implementation_defined;  (built in)

  type INTEGER is range -2147483648 to 2147483647;

  -- type universal_real is range implementation_defined;  (built in)

  type REAL is range -1.7976931348623157e308 to 1.7976931348623157e308;

  type TIME is range -9223372036854775807 - 1 to 9223372036854775807
    units
      fs;
      ps = 1000 fs;
      ns = 1000 ps;
      us = 1000 ns;
      ms = 1000 us;
      sec = 1000 ms;
      min = 60 sec;
      hr = 60 min;
    end units;

  subtype DELAY_LENGTH is TIME range 0 fs to TIME'HIGH;

  -- The current simulation time (14.7.5.1).
  impure function NOW return DELAY_LENGTH;

  subtype NATURAL is INTEGER range 0 to INTEGER'HIGH;

  subtype POSITIVE is INTEGER range 1 to INTEGER'HIGH;

  type STRING is array (POSITIVE range <>) of CHARACTER;

  type BOOLEAN_VECTOR is array (NATURAL range <>) of BOOLEAN;

  type BIT_VECTOR is array (NATURAL range <>) of BIT;

  type INTEGER_VECTOR is array (NATURAL range <>) of INTEGER;

  type REAL_VECTOR is array (NATURAL range <>) of REAL;

  type TIME_VECTOR is array (NATURAL range <>) of TIME;

  type FILE_OPEN_KIND is (READ_MODE, WRITE_MODE, APPEND_MODE);

  type FILE_OPEN_STATUS is (OPEN_OK, STATUS_ERROR, NAME_ERROR, MODE_ERROR);

  attribute FOREIGN : STRING;

  attribute FOREIGN of NOW [return DELAY_LENGTH] : function is
    "downto:intrinsic std.standard.now [return delay_length]";

end package STANDARD;
