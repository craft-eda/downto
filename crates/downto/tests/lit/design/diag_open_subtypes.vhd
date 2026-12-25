-- An open index range is unknown for a reason of the object that has it, also
-- where another object of the same subtype comes before it: one entry for
-- each port of the root, and for a constant the error that leaves it without
-- a value (DS-4, DS-12, LRM 5.3.2.2).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK: unit 0: work.top(a)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: bit_vector = std.standard.bit_vector array (type 0 range unknown 0) of type 1
-- CHECK-NEXT: type 3: rows = work.pack.rows array (type 0 range unknown 0) of type 2
-- CHECK-NEXT: type 4: bit_vector = std.standard.bit_vector array (type 0 range unknown 1) of type 1
-- CHECK-NEXT: type 5: rows = work.pack.rows array (type 0 range unknown 1) of type 4
-- CHECK-NEXT: type 6: bit_vector = std.standard.bit_vector array (type 0 range unknown 2) of type 1
-- CHECK-NEXT: type 7: bit_vector = std.standard.bit_vector array (type 0 range unknown 3) of type 1
-- CHECK-NEXT: type 8: bit_vector = std.standard.bit_vector array (type 0 range unknown 4) of type 1
-- CHECK-NEXT: type 9: bit_vector = std.standard.bit_vector array (type 0 range unknown 5) of type 1
-- CHECK-NEXT: type 10: bit_vector = std.standard.bit_vector array (type 0 range unknown 6) of type 1
-- CHECK-NEXT: type 11: work.pack.rows array (type 0 range 0 to 1) of type 10
-- CHECK-NEXT: unknown 0: an index range of port m1: unconstrained, DT0600 at t.vhd:{{[0-9.]+}}: an index range of port m1 is open, and no actual gives it (LRM 5.3.2.2, 14.2) (in work.top(a))
-- CHECK-NEXT: unknown 1: an index range of port m2: unconstrained, DT0600 at t.vhd:{{[0-9.]+}}: an index range of port m2 is open, and no actual gives it (LRM 5.3.2.2, 14.2) (in work.top(a))
-- CHECK-NEXT: unknown 2: an index range of port p1: unconstrained, DT0600 at t.vhd:{{[0-9.]+}}: an index range of port p1 is open, and no actual gives it (LRM 5.3.2.2, 14.2) (in work.top(a))
-- CHECK-NEXT: unknown 3: an index range of port p2: unconstrained, DT0600 at t.vhd:{{[0-9.]+}}: an index range of port p2 is open, and no actual gives it (LRM 5.3.2.2, 14.2) (in work.top(a))
-- CHECK-NEXT: unknown 4: the value of constant c1: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch1 is not declared
-- CHECK-NEXT: unknown 5: the value of constant c2: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch2 is not declared
-- CHECK-NEXT: unknown 6: the value of constant c3: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch3 is not declared
-- CHECK-NEXT: port m1 : in type 3, unresolved at
-- CHECK-NEXT: port m2 : in type 5, unresolved at
-- CHECK-NEXT: port p1 : in type 6, unresolved at
-- CHECK-NEXT: port p2 : in type 7, unresolved at
-- CHECK-NEXT: constant c1 : type 8 = unknown 4 at
-- CHECK-NEXT: constant c2 : type 9 = unknown 5 at
-- CHECK-NEXT: constant c3 : type 11 = unknown 6 at
-- FILE: t.vhd
package pack is
  type rows is array (natural range <>) of bit_vector;
end package;
use work.pack.all;
entity top is
  port (m1, m2 : in rows; p1, p2 : in bit_vector);
end entity;
architecture a of top is
  constant c1 : bit_vector := nosuch1;
  constant c2 : bit_vector := nosuch2;
  constant c3 : rows(0 to 1) := nosuch3;
begin
end architecture;
