-- The procedures of STD.TEXTIO on lines are evaluated (LRM 16.4). WRITE
-- appends the string representation of a value (5.7) with JUSTIFIED and
-- FIELD; a REAL is written in fixed form with DIGITS digits; a TIME as a
-- multiple of UNIT, with NS by default. BWRITE, OWRITE and HWRITE write
-- binary, octal and hexadecimal digits. READ skips leading whitespace,
-- except for a CHARACTER or a STRING, and leaves the rest of the line; with
-- GOOD, a malformed field gives FALSE and leaves the line as it was. SREAD
-- reads a word; HREAD and OREAD accept an underscore between digits.
-- WRITELINE to OUTPUT and TEE are collected as effects, shown after the
-- constant, and nothing is written; TEE on OUTPUT writes the line there
-- twice. Each leaves the line designating a null string. NVC 1.23.1 and
-- GHDL 6.1.0 give the same values and print the same lines.
-- RUN: downto eval t.vhd | FileCheck %s
-- CHECK: work.t package t.vhd
-- CHECK-NEXT: work.t package body t.vhd
-- CHECK-NEXT: work.u package t.vhd
-- CHECK-NEXT:   constant work.u.c_written = "n=-42 true 1 1010 c" (1 to 19)
-- CHECK-NEXT:   constant work.u.c_justified = "   7|7   |12345|   ab" (1 to 21)
-- CHECK-NEXT:   constant work.u.c_bits = "A5 56 011" (1 to 9)
-- CHECK-NEXT:   constant work.u.c_reals = "2.500    -0.12 100.0" (1 to 20)
-- CHECK-NEXT:   constant work.u.c_times = "5000 ps 2.5 ns 3000 ns" (1 to 22)
-- CHECK-NEXT:   constant work.u.c_read_back = 11972
-- CHECK-NEXT:   constant work.u.c_read_kinds = "qfalse10110xyz15true2.5" (1 to 23)
-- CHECK-NEXT:   constant work.u.c_spaced = "[ ][a ][b]" (1 to 10)
-- CHECK-NEXT:   constant work.u.c_read_digits = "00111100 111101 true" (1 to 20)
-- CHECK-NEXT:   constant work.u.c_malformed = "falsefalseabc" (1 to 13)
-- CHECK-NEXT:   constant work.u.c_words = "ab/cd" (1 to 5)
-- CHECK-NEXT:   constant work.u.c_printed = 0
-- CHECK-NEXT:     effect: line "hello" to "STD_OUTPUT"
-- CHECK-NEXT:     effect: line "bye" to "STD_OUTPUT"
-- CHECK-NEXT:     effect: line "bye" to "STD_OUTPUT"
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
use std.textio.all;
package t is
  impure function written return string;
  impure function justified return string;
  impure function bits return string;
  impure function reals return string;
  impure function times return string;
  impure function read_back return integer;
  impure function read_kinds return string;
  impure function spaced return string;
  impure function read_digits return string;
  impure function malformed return string;
  impure function words return string;
  impure function printed return integer;
end package;
package body t is
  -- WRITE appends the string representation of each value (LRM 16.4).
  impure function written return string is
    variable l : line;
  begin
    write(l, string'("n="));
    write(l, -42);
    write(l, ' ');
    write(l, true);
    write(l, ' ');
    write(l, bit'('1'));
    write(l, ' ');
    write(l, bit_vector'("1010"));
    write(l, ' ');
    write(l, character'('c'));
    return l.all;
  end function;
  -- JUSTIFIED and FIELD pad with spaces; a value longer than FIELD is
  -- written whole.
  impure function justified return string is
    variable l : line;
  begin
    write(l, 7, right, 4);
    write(l, '|');
    write(l, 7, left, 4);
    write(l, '|');
    write(l, 12345, right, 2);
    write(l, '|');
    write(l, string'("ab"), right, 5);
    return l.all;
  end function;
  -- OWRITE, HWRITE and BWRITE write octal, hexadecimal and binary digits.
  impure function bits return string is
    variable l : line;
  begin
    hwrite(l, bit_vector'(x"A5"));
    write(l, ' ');
    owrite(l, bit_vector'("101110"));
    write(l, ' ');
    bwrite(l, bit_vector'("011"));
    return l.all;
  end function;
  -- A real is written in standard form with DIGITS = 0, else in fixed
  -- form with DIGITS digits after the point.
  impure function reals return string is
    variable l : line;
  begin
    write(l, 2.5, digits => 3);
    write(l, ' ');
    write(l, -0.125, right, 8, 2);
    write(l, ' ');
    write(l, 100.0, digits => 1);
    return l.all;
  end function;
  -- A time is written as a multiple of UNIT, with the unit's name.
  impure function times return string is
    variable l : line;
  begin
    write(l, 5 ns, unit => ps);
    write(l, ' ');
    write(l, 2500 ps, unit => ns);
    write(l, ' ');
    write(l, 3 us);
    return l.all;
  end function;
  -- READ skips leading whitespace, reads one value and leaves the rest.
  impure function read_back return integer is
    variable l : line;
    variable a, b : integer;
    variable ok : boolean;
  begin
    write(l, string'("  12 -30 x"));
    read(l, a, ok);
    assert ok;
    read(l, b);
    return a * 1000 + b + l'length;
  end function;
  -- READ of a CHARACTER or a STRING skips no whitespace.
  impure function spaced return string is
    variable l : line;
    variable ch : character;
    variable s : string(1 to 2);
  begin
    write(l, string'(" a b"));
    read(l, ch);
    read(l, s);
    return "[" & ch & "][" & s & "][" & l.all & "]";
  end function;
  impure function read_kinds return string is
    variable l : line;
    variable ch : character;
    variable bo : boolean;
    variable bi : bit;
    variable bv : bit_vector(1 to 4);
    variable s : string(1 to 3);
    variable tm : time;
    variable r : real;
    variable ok : boolean;
    variable o : line;
  begin
    write(l, string'("xyzq FALSE 1 0110 15 ns 2.5"));
    read(l, s);
    read(l, ch);
    read(l, bo);
    read(l, bi);
    read(l, bv);
    read(l, tm, ok);
    read(l, r);
    write(o, ch);
    write(o, bo);
    write(o, bi);
    write(o, bv);
    write(o, s);
    write(o, tm / 1 ns);
    write(o, ok);
    write(o, r, digits => 1);
    return o.all;
  end function;
  -- HREAD and OREAD read digits of the radix; an underscore may separate
  -- digits.
  impure function read_digits return string is
    variable l, o : line;
    variable h : bit_vector(7 downto 0);
    variable q : bit_vector(5 downto 0);
    variable ok : boolean;
  begin
    write(l, string'(" 3_c 75"));
    hread(l, h, ok);
    oread(l, q);
    bwrite(o, h);
    write(o, ' ');
    bwrite(o, q);
    write(o, ' ');
    write(o, ok);
    return o.all;
  end function;
  -- A malformed field gives GOOD = FALSE and leaves the line unchanged.
  impure function malformed return string is
    variable l, o : line;
    variable n : integer;
    variable b : boolean;
    variable ok : boolean;
  begin
    write(l, string'("abc"));
    read(l, n, ok);
    write(o, ok);
    read(l, b, ok);
    write(o, ok);
    write(o, l.all);
    return o.all;
  end function;
  -- SREAD reads a word; SWRITE writes a string.
  impure function words return string is
    variable l, o : line;
    variable w : string(1 to 5);
    variable n : natural;
  begin
    write(l, string'("  ab cd"));
    sread(l, w, n);
    swrite(o, w(1 to n));
    swrite(o, "/");
    sread(l, w, n);
    swrite(o, w(1 to n));
    return o.all;
  end function;
  -- WRITELINE to OUTPUT is an effect: it is collected and the line
  -- designates a null string afterwards.
  impure function printed return integer is
    variable l : line;
  begin
    write(l, string'("hello"));
    writeline(output, l);
    swrite(l, "bye");
    tee(output, l);
    return l'length;
  end function;
end package body;
use work.t.all;
package u is
  constant c_written : string := written;
  constant c_justified : string := justified;
  constant c_bits : string := bits;
  constant c_reals : string := reals;
  constant c_times : string := times;
  constant c_read_back : integer := read_back;
  constant c_read_kinds : string := read_kinds;
  constant c_spaced : string := spaced;
  constant c_read_digits : string := read_digits;
  constant c_malformed : string := malformed;
  constant c_words : string := words;
  constant c_printed : integer := printed;
end package;
