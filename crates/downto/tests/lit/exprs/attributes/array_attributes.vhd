-- Predefined attributes of arrays (LRM 16.2.3) take a constrained array
-- subtype or an array object, including an access value to one, and an
-- optional dimension; both reference tools accept every one.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 37..43 1 to 3 : std.standard.integer range
-- CHECK-NEXT: 37..38 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 42..43 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 45..51 0 to 1 : std.standard.integer range
-- CHECK-NEXT: 45..46 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 50..51 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 130..140 7 downto 0 : std.standard.integer range
-- CHECK-NEXT: 130..131 7 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 139..140 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 198..225 (others => (others => '0')) : work.p.matrix
-- CHECK-NEXT: 209..224 (others => '0') : work.p.matrix subaggregate
-- CHECK-NEXT: 220..223 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT: 254..265 m'length(2) : std.standard.integer (from universal_integer) attribute length
-- CHECK-NEXT: 254..255 m : work.p.matrix
-- CHECK-NEXT: 263..264 2 : universal_integer
-- CHECK-NEXT: 294..303 m'left(1) : std.standard.integer attribute left
-- CHECK-NEXT: 294..295 m : work.p.matrix
-- CHECK-NEXT: 301..302 1 : universal_integer
-- CHECK-NEXT: 332..346 byte'ascending : std.standard.boolean attribute ascending
-- CHECK-NEXT: 375..384 byte'high : std.standard.integer attribute high
-- CHECK-NEXT: 413..428 matrix'right(2) : std.standard.integer attribute right
-- CHECK-NEXT: 426..427 2 : universal_integer
-- CHECK-NEXT: work.p package body t.vhd
-- CHECK-NEXT: 526..527 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 578..585 v'range : std.standard.integer attribute range
-- CHECK-NEXT: 578..579 v : work.p.vec
-- CHECK-NEXT: 597..598 n : std.standard.integer
-- CHECK-NEXT: 602..607 n + 1 : std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 602..603 n : std.standard.integer
-- CHECK-NEXT: 606..607 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 636..654 byte'reverse_range : std.standard.integer attribute reverse_range
-- CHECK-NEXT: 666..667 n : std.standard.integer
-- CHECK-NEXT: 671..676 n + 1 : std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 671..672 n : std.standard.integer
-- CHECK-NEXT: 675..676 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 703..732 n + ptr'length + ptr.all'high : std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 703..717 n + ptr'length : std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 703..704 n : std.standard.integer
-- CHECK-NEXT: 707..717 ptr'length : std.standard.integer (from universal_integer) attribute length
-- CHECK-NEXT: 707..710 ptr : work.p.vec_ptr
-- CHECK-NEXT: 720..732 ptr.all'high : std.standard.integer attribute high
-- CHECK-NEXT: 720..727 ptr.all : work.p.vec dereference
-- CHECK-NEXT: 720..723 ptr : work.p.vec_ptr
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type matrix is array (1 to 3, 0 to 1) of bit;
  type vec is array (natural range <>) of bit;
  subtype byte is vec(7 downto 0);
  type vec_ptr is access vec;
  constant m : matrix := (others => (others => '0'));
  constant c1 : integer := m'length(2);
  constant c2 : integer := m'left(1);
  constant c3 : boolean := byte'ascending;
  constant c4 : natural := byte'high;
  constant c5 : integer := matrix'right(2);
end;
package body p is
  function count (v : vec) return natural is
    variable n : natural := 0;
    variable ptr : vec_ptr;
  begin
    for i in v'range loop
      n := n + 1;
    end loop;
    for i in byte'reverse_range loop
      n := n + 1;
    end loop;
    return n + ptr'length + ptr.all'high;
  end;
end;
