-- The operand of a qualified expression has the base type of its mark
-- (LRM 9.3.5); an allocator of a constrained array subtype, a record type
-- or a qualified expression takes the access type of its context (LRM
-- 9.3.7). Both reference tools accept it.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 42..48 0 to 3 : std.standard.integer range
-- CHECK-NEXT: 42..43 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 47..48 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: work.p package body t.vhd
-- CHECK-NEXT: 289..290 w : work.p.word_ptr
-- CHECK-NEXT: 294..318 new word'(others => '0') : work.p.word_ptr
-- CHECK-NEXT: 298..318 word'(others => '0') : std.standard.bit_vector qualified
-- CHECK-NEXT: 303..318 (others => '0') : std.standard.bit_vector
-- CHECK-NEXT: 314..317 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT: 324..325 w : work.p.word_ptr
-- CHECK-NEXT: 329..351 new bit_vector(0 to 7) : work.p.word_ptr
-- CHECK-NEXT: 344..350 0 to 7 : std.standard.integer range
-- CHECK-NEXT: 344..345 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 349..350 7 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 357..358 w : work.p.word_ptr
-- CHECK-NEXT: 362..370 new word : work.p.word_ptr
-- CHECK-NEXT: 376..377 r : work.p.rec_ptr
-- CHECK-NEXT: 381..407 new rec'(a => 1, b => '1') : work.p.rec_ptr
-- CHECK-NEXT: 385..407 rec'(a => 1, b => '1') : work.p.rec qualified
-- CHECK-NEXT: 389..407 (a => 1, b => '1') : work.p.rec
-- CHECK-NEXT: 395..396 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 403..406 '1' : std.standard.bit via std.standard.'1'[1]
-- CHECK-NEXT: 413..414 r : work.p.rec_ptr
-- CHECK-NEXT: 418..425 new rec : work.p.rec_ptr
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  subtype word is bit_vector(0 to 3);
  type word_ptr is access bit_vector;
  type rec is record
    a : integer;
    b : bit;
  end record;
  type rec_ptr is access rec;
end;
package body p is
  procedure q is
    variable w : word_ptr;
    variable r : rec_ptr;
  begin
    w := new word'(others => '0');
    w := new bit_vector(0 to 7);
    w := new word;
    r := new rec'(a => 1, b => '1');
    r := new rec;
  end;
end;
