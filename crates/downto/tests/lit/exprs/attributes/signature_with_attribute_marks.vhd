-- The type marks of a signature can be attribute names, and a generic type of an
-- interface package is a type like any other there (LRM 4.5.3, 6.5.3, 16.2.2, 16.2.3):
-- each of these specifications decorates the subprogram its signature selects (LRM 7.2).
-- diag_signature_with_attribute_marks.vhd is the twin.
-- RUN: downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: 358..373 look [h.s]'note : std.standard.string attribute note
-- CHECK: 1251..1280 look [w'element'element]'note : std.standard.string attribute note
-- CHECK: 1308..1333 look [words'element]'note : std.standard.string attribute note
-- CHECK: 1361..1396 f [a'subtype return w'element]'note : std.standard.string attribute note
-- CHECK-NOT: error
-- CHECK-NOT: DT0600
-- FILE: t.vhd
package holder is
  generic (type t);
  subtype s is t;
end package;
package gp is
  generic (package h is new work.holder generic map (<>));
  procedure look(x : h.t);
  procedure look(x : bit);
  attribute note : string;
  attribute note of look [h.s] : procedure is "generic";
  attribute note of look [bit] : procedure is "bit";
  constant c : string := look [h.s]'note;
end package;
entity top is
end entity;
architecture rtl of top is
  type words is array (natural range <>) of bit_vector(1 downto 0);
  signal a : bit;
  signal w : words(0 to 1);
  procedure look(x : bit) is begin end procedure;
  procedure look(x : bit_vector) is begin end procedure;
  procedure look(x : integer) is begin end procedure;
  function f(x : bit) return bit is begin return x; end function;
  function f(x : bit) return bit_vector is begin return (x, x); end function;
  attribute note : string;
  attribute note of look [a'subtype] : procedure is "object";
  attribute note of look [w'element] : procedure is "element";
  attribute note of look [integer] : procedure is "named";
  attribute note of f [bit return words'element'element] : function is "nested";
  attribute note of f [bit return w(0)'subtype] : function is "indexed";
  constant c1 : string := look [w'element'element]'note;
  constant c2 : string := look [words'element]'note;
  constant c3 : string := f [a'subtype return w'element]'note;
begin
end architecture;
