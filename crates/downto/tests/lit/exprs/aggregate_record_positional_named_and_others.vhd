-- A record aggregate gives each element a value of its type, by position,
-- by element name or by others; positional associations come first, and
-- one association may name elements of one type (LRM 9.3.3.1, 9.3.3.2).
-- Both reference tools accept it.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 70..76 0 to 1 : std.standard.integer range
-- CHECK-NEXT: 70..71 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 75..76 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 133..145 (1, "01", 2) : work.p.rec
-- CHECK-NEXT: 134..135 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 137..141 "01" : std.standard.bit_vector
-- CHECK-NEXT: 143..144 2 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 170..192 (1, c => 3, b => "10") : work.p.rec
-- CHECK-NEXT: 171..172 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 179..180 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 187..191 "10" : std.standard.bit_vector
-- CHECK-NEXT: 217..241 (b => "11", others => 4) : work.p.rec
-- CHECK-NEXT: 223..227 "11" : std.standard.bit_vector
-- CHECK-NEXT: 239..240 4 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 266..289 (a | c => 5, b => "00") : work.p.rec
-- CHECK-NEXT: 276..277 5 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 284..288 "00" : std.standard.bit_vector
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type rec is record
    a : integer;
    b : bit_vector(0 to 1);
    c : integer;
  end record;
  constant r1 : rec := (1, "01", 2);
  constant r2 : rec := (1, c => 3, b => "10");
  constant r3 : rec := (b => "11", others => 4);
  constant r4 : rec := (a | c => 5, b => "00");
end;
