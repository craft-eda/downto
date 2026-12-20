-- Package TEXTIO for the VHDL-2008 profile of downto.
--
-- Written for the downto project from the facts of IEEE Std 1076-2008,
-- clause 16.4. See PROVENANCE.md in the crate root.
--
-- Implicit declarations. The analyser derives the following from the
-- type declarations below and they are deliberately not written out:
--   * for the file type TEXT (5.5.2): FILE_OPEN (both forms), FILE_CLOSE,
--     READ, WRITE, FLUSH and ENDFILE;
--   * for the access type LINE (5.4.3): DEALLOCATE;
--   * for SIDE: the predefined operations of an enumeration type.
--
-- Every subprogram declared here is decorated with the FOREIGN attribute
-- and implemented by an intrinsic. The package body holds placeholder
-- bodies so that the design file is complete.

package TEXTIO is

  type LINE is access STRING;

  type TEXT is file of STRING;

  type SIDE is (RIGHT, LEFT);

  subtype WIDTH is NATURAL;

  function JUSTIFY (VALUE : STRING; JUSTIFIED : SIDE := RIGHT; FIELD : WIDTH := 0) return STRING;

  file INPUT : TEXT open READ_MODE is "STD_INPUT";

  file OUTPUT : TEXT open WRITE_MODE is "STD_OUTPUT";

  procedure READLINE (file F : TEXT; L : inout LINE);

  procedure READ (L : inout LINE; VALUE : out BIT; GOOD : out BOOLEAN);
  procedure READ (L : inout LINE; VALUE : out BIT);
  procedure READ (L : inout LINE; VALUE : out BIT_VECTOR; GOOD : out BOOLEAN);
  procedure READ (L : inout LINE; VALUE : out BIT_VECTOR);
  procedure READ (L : inout LINE; VALUE : out BOOLEAN; GOOD : out BOOLEAN);
  procedure READ (L : inout LINE; VALUE : out BOOLEAN);
  procedure READ (L : inout LINE; VALUE : out CHARACTER; GOOD : out BOOLEAN);
  procedure READ (L : inout LINE; VALUE : out CHARACTER);
  procedure READ (L : inout LINE; VALUE : out INTEGER; GOOD : out BOOLEAN);
  procedure READ (L : inout LINE; VALUE : out INTEGER);
  procedure READ (L : inout LINE; VALUE : out REAL; GOOD : out BOOLEAN);
  procedure READ (L : inout LINE; VALUE : out REAL);
  procedure READ (L : inout LINE; VALUE : out STRING; GOOD : out BOOLEAN);
  procedure READ (L : inout LINE; VALUE : out STRING);
  procedure READ (L : inout LINE; VALUE : out TIME; GOOD : out BOOLEAN);
  procedure READ (L : inout LINE; VALUE : out TIME);

  procedure SREAD (L : inout LINE; VALUE : out STRING; STRLEN : out NATURAL);

  alias STRING_READ is SREAD [LINE, STRING, NATURAL];

  alias BREAD is READ [LINE, BIT_VECTOR, BOOLEAN];
  alias BREAD is READ [LINE, BIT_VECTOR];

  alias BINARY_READ is READ [LINE, BIT_VECTOR, BOOLEAN];
  alias BINARY_READ is READ [LINE, BIT_VECTOR];

  procedure OREAD (L : inout LINE; VALUE : out BIT_VECTOR; GOOD : out BOOLEAN);
  procedure OREAD (L : inout LINE; VALUE : out BIT_VECTOR);

  alias OCTAL_READ is OREAD [LINE, BIT_VECTOR, BOOLEAN];
  alias OCTAL_READ is OREAD [LINE, BIT_VECTOR];

  procedure HREAD (L : inout LINE; VALUE : out BIT_VECTOR; GOOD : out BOOLEAN);
  procedure HREAD (L : inout LINE; VALUE : out BIT_VECTOR);

  alias HEX_READ is HREAD [LINE, BIT_VECTOR, BOOLEAN];
  alias HEX_READ is HREAD [LINE, BIT_VECTOR];

  procedure WRITELINE (file F : TEXT; L : inout LINE);

  procedure TEE (file F : TEXT; L : inout LINE);

  procedure WRITE (L : inout LINE;
                   VALUE : in BIT;
                   JUSTIFIED : in SIDE := RIGHT;
                   FIELD : in WIDTH := 0);

  procedure WRITE (L : inout LINE;
                   VALUE : in BIT_VECTOR;
                   JUSTIFIED : in SIDE := RIGHT;
                   FIELD : in WIDTH := 0);

  procedure WRITE (L : inout LINE;
                   VALUE : in BOOLEAN;
                   JUSTIFIED : in SIDE := RIGHT;
                   FIELD : in WIDTH := 0);

  procedure WRITE (L : inout LINE;
                   VALUE : in CHARACTER;
                   JUSTIFIED : in SIDE := RIGHT;
                   FIELD : in WIDTH := 0);

  procedure WRITE (L : inout LINE;
                   VALUE : in INTEGER;
                   JUSTIFIED : in SIDE := RIGHT;
                   FIELD : in WIDTH := 0);

  procedure WRITE (L : inout LINE;
                   VALUE : in REAL;
                   JUSTIFIED : in SIDE := RIGHT;
                   FIELD : in WIDTH := 0;
                   DIGITS : in NATURAL := 0);

  procedure WRITE (L : inout LINE; VALUE : in REAL; FORMAT : in STRING);

  procedure WRITE (L : inout LINE;
                   VALUE : in STRING;
                   JUSTIFIED : in SIDE := RIGHT;
                   FIELD : in WIDTH := 0);

  procedure WRITE (L : inout LINE;
                   VALUE : in TIME;
                   JUSTIFIED : in SIDE := RIGHT;
                   FIELD : in WIDTH := 0;
                   UNIT : in TIME := ns);

  alias SWRITE is WRITE [LINE, STRING, SIDE, WIDTH];

  alias STRING_WRITE is WRITE [LINE, STRING, SIDE, WIDTH];

  alias BWRITE is WRITE [LINE, BIT_VECTOR, SIDE, WIDTH];

  alias BINARY_WRITE is WRITE [LINE, BIT_VECTOR, SIDE, WIDTH];

  procedure OWRITE (L : inout LINE;
                    VALUE : in BIT_VECTOR;
                    JUSTIFIED : in SIDE := RIGHT;
                    FIELD : in WIDTH := 0);

  alias OCTAL_WRITE is OWRITE [LINE, BIT_VECTOR, SIDE, WIDTH];

  procedure HWRITE (L : inout LINE;
                    VALUE : in BIT_VECTOR;
                    JUSTIFIED : in SIDE := RIGHT;
                    FIELD : in WIDTH := 0);

  alias HEX_WRITE is HWRITE [LINE, BIT_VECTOR, SIDE, WIDTH];

  -- Intrinsic bindings (see PROVENANCE.md).

  attribute FOREIGN of JUSTIFY [STRING, SIDE, WIDTH return STRING] : function is
    "downto:intrinsic std.textio.justify [string, side, width return string]";
  attribute FOREIGN of READLINE [TEXT, LINE] : procedure is
    "downto:intrinsic std.textio.readline [text, line]";
  attribute FOREIGN of READ [LINE, BIT, BOOLEAN] : procedure is
    "downto:intrinsic std.textio.read [line, bit, boolean]";
  attribute FOREIGN of READ [LINE, BIT] : procedure is
    "downto:intrinsic std.textio.read [line, bit]";
  attribute FOREIGN of READ [LINE, BIT_VECTOR, BOOLEAN] : procedure is
    "downto:intrinsic std.textio.read [line, bit_vector, boolean]";
  attribute FOREIGN of READ [LINE, BIT_VECTOR] : procedure is
    "downto:intrinsic std.textio.read [line, bit_vector]";
  attribute FOREIGN of READ [LINE, BOOLEAN, BOOLEAN] : procedure is
    "downto:intrinsic std.textio.read [line, boolean, boolean]";
  attribute FOREIGN of READ [LINE, BOOLEAN] : procedure is
    "downto:intrinsic std.textio.read [line, boolean]";
  attribute FOREIGN of READ [LINE, CHARACTER, BOOLEAN] : procedure is
    "downto:intrinsic std.textio.read [line, character, boolean]";
  attribute FOREIGN of READ [LINE, CHARACTER] : procedure is
    "downto:intrinsic std.textio.read [line, character]";
  attribute FOREIGN of READ [LINE, INTEGER, BOOLEAN] : procedure is
    "downto:intrinsic std.textio.read [line, integer, boolean]";
  attribute FOREIGN of READ [LINE, INTEGER] : procedure is
    "downto:intrinsic std.textio.read [line, integer]";
  attribute FOREIGN of READ [LINE, REAL, BOOLEAN] : procedure is
    "downto:intrinsic std.textio.read [line, real, boolean]";
  attribute FOREIGN of READ [LINE, REAL] : procedure is
    "downto:intrinsic std.textio.read [line, real]";
  attribute FOREIGN of READ [LINE, STRING, BOOLEAN] : procedure is
    "downto:intrinsic std.textio.read [line, string, boolean]";
  attribute FOREIGN of READ [LINE, STRING] : procedure is
    "downto:intrinsic std.textio.read [line, string]";
  attribute FOREIGN of READ [LINE, TIME, BOOLEAN] : procedure is
    "downto:intrinsic std.textio.read [line, time, boolean]";
  attribute FOREIGN of READ [LINE, TIME] : procedure is
    "downto:intrinsic std.textio.read [line, time]";
  attribute FOREIGN of SREAD [LINE, STRING, NATURAL] : procedure is
    "downto:intrinsic std.textio.sread [line, string, natural]";
  attribute FOREIGN of OREAD [LINE, BIT_VECTOR, BOOLEAN] : procedure is
    "downto:intrinsic std.textio.oread [line, bit_vector, boolean]";
  attribute FOREIGN of OREAD [LINE, BIT_VECTOR] : procedure is
    "downto:intrinsic std.textio.oread [line, bit_vector]";
  attribute FOREIGN of HREAD [LINE, BIT_VECTOR, BOOLEAN] : procedure is
    "downto:intrinsic std.textio.hread [line, bit_vector, boolean]";
  attribute FOREIGN of HREAD [LINE, BIT_VECTOR] : procedure is
    "downto:intrinsic std.textio.hread [line, bit_vector]";
  attribute FOREIGN of WRITELINE [TEXT, LINE] : procedure is
    "downto:intrinsic std.textio.writeline [text, line]";
  attribute FOREIGN of TEE [TEXT, LINE] : procedure is
    "downto:intrinsic std.textio.tee [text, line]";
  attribute FOREIGN of WRITE [LINE, BIT, SIDE, WIDTH] : procedure is
    "downto:intrinsic std.textio.write [line, bit, side, width]";
  attribute FOREIGN of WRITE [LINE, BIT_VECTOR, SIDE, WIDTH] : procedure is
    "downto:intrinsic std.textio.write [line, bit_vector, side, width]";
  attribute FOREIGN of WRITE [LINE, BOOLEAN, SIDE, WIDTH] : procedure is
    "downto:intrinsic std.textio.write [line, boolean, side, width]";
  attribute FOREIGN of WRITE [LINE, CHARACTER, SIDE, WIDTH] : procedure is
    "downto:intrinsic std.textio.write [line, character, side, width]";
  attribute FOREIGN of WRITE [LINE, INTEGER, SIDE, WIDTH] : procedure is
    "downto:intrinsic std.textio.write [line, integer, side, width]";
  attribute FOREIGN of WRITE [LINE, REAL, SIDE, WIDTH, NATURAL] : procedure is
    "downto:intrinsic std.textio.write [line, real, side, width, natural]";
  attribute FOREIGN of WRITE [LINE, REAL, STRING] : procedure is
    "downto:intrinsic std.textio.write [line, real, string]";
  attribute FOREIGN of WRITE [LINE, STRING, SIDE, WIDTH] : procedure is
    "downto:intrinsic std.textio.write [line, string, side, width]";
  attribute FOREIGN of WRITE [LINE, TIME, SIDE, WIDTH, TIME] : procedure is
    "downto:intrinsic std.textio.write [line, time, side, width, time]";
  attribute FOREIGN of OWRITE [LINE, BIT_VECTOR, SIDE, WIDTH] : procedure is
    "downto:intrinsic std.textio.owrite [line, bit_vector, side, width]";
  attribute FOREIGN of HWRITE [LINE, BIT_VECTOR, SIDE, WIDTH] : procedure is
    "downto:intrinsic std.textio.hwrite [line, bit_vector, side, width]";

end package TEXTIO;

-- Placeholder bodies. Each subprogram above is decorated with FOREIGN and is
-- executed by an intrinsic; reaching one of these bodies is a failure.

package body TEXTIO is

  function JUSTIFY (VALUE : STRING; JUSTIFIED : SIDE := RIGHT; FIELD : WIDTH := 0) return STRING is
  begin
    report "intrinsic not bound" severity FAILURE;
  end function JUSTIFY;

  procedure READLINE (file F : TEXT; L : inout LINE) is
  begin
    report "intrinsic not bound" severity FAILURE;
  end procedure READLINE;

  procedure READ (L : inout LINE; VALUE : out BIT; GOOD : out BOOLEAN) is
  begin
    report "intrinsic not bound" severity FAILURE;
  end procedure READ;

  procedure READ (L : inout LINE; VALUE : out BIT) is
  begin
    report "intrinsic not bound" severity FAILURE;
  end procedure READ;

  procedure READ (L : inout LINE; VALUE : out BIT_VECTOR; GOOD : out BOOLEAN) is
  begin
    report "intrinsic not bound" severity FAILURE;
  end procedure READ;

  procedure READ (L : inout LINE; VALUE : out BIT_VECTOR) is
  begin
    report "intrinsic not bound" severity FAILURE;
  end procedure READ;

  procedure READ (L : inout LINE; VALUE : out BOOLEAN; GOOD : out BOOLEAN) is
  begin
    report "intrinsic not bound" severity FAILURE;
  end procedure READ;

  procedure READ (L : inout LINE; VALUE : out BOOLEAN) is
  begin
    report "intrinsic not bound" severity FAILURE;
  end procedure READ;

  procedure READ (L : inout LINE; VALUE : out CHARACTER; GOOD : out BOOLEAN) is
  begin
    report "intrinsic not bound" severity FAILURE;
  end procedure READ;

  procedure READ (L : inout LINE; VALUE : out CHARACTER) is
  begin
    report "intrinsic not bound" severity FAILURE;
  end procedure READ;

  procedure READ (L : inout LINE; VALUE : out INTEGER; GOOD : out BOOLEAN) is
  begin
    report "intrinsic not bound" severity FAILURE;
  end procedure READ;

  procedure READ (L : inout LINE; VALUE : out INTEGER) is
  begin
    report "intrinsic not bound" severity FAILURE;
  end procedure READ;

  procedure READ (L : inout LINE; VALUE : out REAL; GOOD : out BOOLEAN) is
  begin
    report "intrinsic not bound" severity FAILURE;
  end procedure READ;

  procedure READ (L : inout LINE; VALUE : out REAL) is
  begin
    report "intrinsic not bound" severity FAILURE;
  end procedure READ;

  procedure READ (L : inout LINE; VALUE : out STRING; GOOD : out BOOLEAN) is
  begin
    report "intrinsic not bound" severity FAILURE;
  end procedure READ;

  procedure READ (L : inout LINE; VALUE : out STRING) is
  begin
    report "intrinsic not bound" severity FAILURE;
  end procedure READ;

  procedure READ (L : inout LINE; VALUE : out TIME; GOOD : out BOOLEAN) is
  begin
    report "intrinsic not bound" severity FAILURE;
  end procedure READ;

  procedure READ (L : inout LINE; VALUE : out TIME) is
  begin
    report "intrinsic not bound" severity FAILURE;
  end procedure READ;

  procedure SREAD (L : inout LINE; VALUE : out STRING; STRLEN : out NATURAL) is
  begin
    report "intrinsic not bound" severity FAILURE;
  end procedure SREAD;

  procedure OREAD (L : inout LINE; VALUE : out BIT_VECTOR; GOOD : out BOOLEAN) is
  begin
    report "intrinsic not bound" severity FAILURE;
  end procedure OREAD;

  procedure OREAD (L : inout LINE; VALUE : out BIT_VECTOR) is
  begin
    report "intrinsic not bound" severity FAILURE;
  end procedure OREAD;

  procedure HREAD (L : inout LINE; VALUE : out BIT_VECTOR; GOOD : out BOOLEAN) is
  begin
    report "intrinsic not bound" severity FAILURE;
  end procedure HREAD;

  procedure HREAD (L : inout LINE; VALUE : out BIT_VECTOR) is
  begin
    report "intrinsic not bound" severity FAILURE;
  end procedure HREAD;

  procedure WRITELINE (file F : TEXT; L : inout LINE) is
  begin
    report "intrinsic not bound" severity FAILURE;
  end procedure WRITELINE;

  procedure TEE (file F : TEXT; L : inout LINE) is
  begin
    report "intrinsic not bound" severity FAILURE;
  end procedure TEE;

  procedure WRITE (L : inout LINE;
                   VALUE : in BIT;
                   JUSTIFIED : in SIDE := RIGHT;
                   FIELD : in WIDTH := 0) is
  begin
    report "intrinsic not bound" severity FAILURE;
  end procedure WRITE;

  procedure WRITE (L : inout LINE;
                   VALUE : in BIT_VECTOR;
                   JUSTIFIED : in SIDE := RIGHT;
                   FIELD : in WIDTH := 0) is
  begin
    report "intrinsic not bound" severity FAILURE;
  end procedure WRITE;

  procedure WRITE (L : inout LINE;
                   VALUE : in BOOLEAN;
                   JUSTIFIED : in SIDE := RIGHT;
                   FIELD : in WIDTH := 0) is
  begin
    report "intrinsic not bound" severity FAILURE;
  end procedure WRITE;

  procedure WRITE (L : inout LINE;
                   VALUE : in CHARACTER;
                   JUSTIFIED : in SIDE := RIGHT;
                   FIELD : in WIDTH := 0) is
  begin
    report "intrinsic not bound" severity FAILURE;
  end procedure WRITE;

  procedure WRITE (L : inout LINE;
                   VALUE : in INTEGER;
                   JUSTIFIED : in SIDE := RIGHT;
                   FIELD : in WIDTH := 0) is
  begin
    report "intrinsic not bound" severity FAILURE;
  end procedure WRITE;

  procedure WRITE (L : inout LINE;
                   VALUE : in REAL;
                   JUSTIFIED : in SIDE := RIGHT;
                   FIELD : in WIDTH := 0;
                   DIGITS : in NATURAL := 0) is
  begin
    report "intrinsic not bound" severity FAILURE;
  end procedure WRITE;

  procedure WRITE (L : inout LINE; VALUE : in REAL; FORMAT : in STRING) is
  begin
    report "intrinsic not bound" severity FAILURE;
  end procedure WRITE;

  procedure WRITE (L : inout LINE;
                   VALUE : in STRING;
                   JUSTIFIED : in SIDE := RIGHT;
                   FIELD : in WIDTH := 0) is
  begin
    report "intrinsic not bound" severity FAILURE;
  end procedure WRITE;

  procedure WRITE (L : inout LINE;
                   VALUE : in TIME;
                   JUSTIFIED : in SIDE := RIGHT;
                   FIELD : in WIDTH := 0;
                   UNIT : in TIME := ns) is
  begin
    report "intrinsic not bound" severity FAILURE;
  end procedure WRITE;

  procedure OWRITE (L : inout LINE;
                    VALUE : in BIT_VECTOR;
                    JUSTIFIED : in SIDE := RIGHT;
                    FIELD : in WIDTH := 0) is
  begin
    report "intrinsic not bound" severity FAILURE;
  end procedure OWRITE;

  procedure HWRITE (L : inout LINE;
                    VALUE : in BIT_VECTOR;
                    JUSTIFIED : in SIDE := RIGHT;
                    FIELD : in WIDTH := 0) is
  begin
    report "intrinsic not bound" severity FAILURE;
  end procedure HWRITE;

end package body TEXTIO;
