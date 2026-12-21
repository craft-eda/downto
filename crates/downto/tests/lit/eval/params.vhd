-- Parameters of calls (LRM 4.2.2.2): a formal of mode out starts from the
-- default of its subtype, never from the actual, and an array formal of
-- mode out takes only the index ranges of the actual (note 2), so `set0`
-- leaves "1000"; a scalar out formal read before it is written starts at
-- SMALL'LEFT, 10. An inout formal is copied back. Two writable actuals that
-- denote the same object or overlapping parts of it make the result depend
-- on the order of copy-back or on the passing mechanism (note 1), so the
-- constant is deferred (`overlap`), as when an array is both an actual of
-- mode in and of mode out (`in_out`) or is written by a nested procedure
-- that also receives it (`reach`); disjoint slices are not. A local of a
-- descending subtype starts at its left bound, a slice of a descending
-- variable passed as an actual keeps its left bound, `and` and `or` do not
-- call their right operand when the left decides, and a default that calls
-- a function is evaluated inside a call. GHDL 6.1.0 gives each value here;
-- NVC 1.23.1 stops at `out_int`, whose actual it copies in.
-- RUN: downto eval t.vhd | FileCheck %s
-- CHECK: work.c package t.vhd
-- CHECK-NEXT:   constant work.c.c_out_vec = "1000" (0 to 3)
-- CHECK-NEXT:   constant work.c.c_out_int = 11
-- CHECK-NEXT:   constant work.c.c_inout_int = 7
-- CHECK-NEXT:   constant work.c.c_same_twice : deferred (overlap)
-- CHECK-NEXT:   constant work.c.c_same_vec : deferred (overlap)
-- CHECK-NEXT:   constant work.c.c_apart = "1001" (0 to 3)
-- CHECK-NEXT:   constant work.c.c_low_local = 10
-- CHECK-NEXT:   constant work.c.c_slice_left = 5
-- CHECK-NEXT:   constant work.c.c_short_and = true
-- CHECK-NEXT:   constant work.c.c_short_or = true
-- CHECK-NEXT:   constant work.c.c_via_default = 4
-- CHECK-NEXT:   constant work.c.c_in_out : deferred (overlap)
-- CHECK-NEXT:   constant work.c.c_reach : deferred (overlap)
-- CHECK-NEXT: work.f package t.vhd
-- CHECK-NEXT:   subtype work.f.small = range 10 to 20
-- CHECK-NEXT: work.f package body t.vhd
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package f is
  subtype small is integer range 10 to 20;
  function out_vec return bit_vector;
  function out_int return integer;
  function inout_int return integer;
  function same_twice return integer;
  function same_vec return bit_vector;
  function apart return bit_vector;
  function low_local return integer;
  function slice_left return integer;
  function short_and(n : integer) return boolean;
  function short_or(n : integer) return boolean;
  function via_default return natural;
  function in_out return bit_vector;
  function reach return bit_vector;
end package;
package body f is
  procedure set0(x : out bit_vector) is
  begin
    x(0) := '1';
  end procedure;
  function out_vec return bit_vector is
    variable v : bit_vector(0 to 3) := "0110";
  begin
    set0(v);
    return v;
  end function;
  procedure bump(x : out small) is
  begin
    x := x + 1;
  end procedure;
  function out_int return integer is
    variable v : integer := 100;
  begin
    bump(v);
    return v;
  end function;
  procedure incr(x : inout integer) is
  begin
    x := x + 2;
  end procedure;
  function inout_int return integer is
    variable v : integer := 5;
  begin
    incr(v);
    return v;
  end function;
  procedure twice(a, b : inout integer) is
  begin
    a := a + 1;
    b := b * 10;
  end procedure;
  function same_twice return integer is
    variable v : integer := 5;
  begin
    twice(v, v);
    return v;
  end function;
  procedure ends(a, b : inout bit_vector) is
  begin
    a(a'left) := '1';
    b(b'right) := '1';
  end procedure;
  function same_vec return bit_vector is
    variable v : bit_vector(0 to 3) := "0000";
  begin
    ends(v(0 to 1), v(1 to 2));
    return v;
  end function;
  function apart return bit_vector is
    variable v : bit_vector(0 to 3) := "0000";
  begin
    ends(v(0 to 1), v(2 to 3));
    return v;
  end function;
  function low_local return integer is
    variable d : integer range 10 downto -10;
  begin
    return d;
  end function;
  procedure left_of(x : inout bit_vector; r : out integer) is
  begin
    r := x'left;
  end procedure;
  function slice_left return integer is
    variable v : bit_vector(7 downto 0) := "11000101";
    variable r : integer;
  begin
    left_of(v(5 downto 2), r);
    return r;
  end function;
  function boom(n : integer) return boolean is
  begin
    assert false report "boom ran" severity failure;
    return true;
  end function;
  function short_and(n : integer) return boolean is
  begin
    return (n > 0 and boom(n)) or n = 0;
  end function;
  function short_or(n : integer) return boolean is
  begin
    return n = 0 or boom(n);
  end function;
  function three return natural is
  begin
    return 3;
  end function;
  function wd(n : natural; m : natural := three) return natural is
  begin
    return n + m;
  end function;
  function via_default return natural is
  begin
    return wd(1);
  end function;
  procedure cp(a : in bit_vector; b : out bit_vector) is
  begin
    b := a;
  end procedure;
  function in_out return bit_vector is
    variable v : bit_vector(0 to 1) := "01";
  begin
    cp(v, v);
    return v;
  end function;
  function reach return bit_vector is
    variable v : bit_vector(0 to 1) := "00";
    procedure inner(x : inout bit_vector) is
    begin
      x(0) := '1';
      v(1) := '1';
    end procedure;
  begin
    inner(v);
    return v;
  end function;
end package body;
use work.f.all;
package c is
  constant c_out_vec : bit_vector := out_vec;
  constant c_out_int : integer := out_int;
  constant c_inout_int : integer := inout_int;
  constant c_same_twice : integer := same_twice;
  constant c_same_vec : bit_vector := same_vec;
  constant c_apart : bit_vector := apart;
  constant c_low_local : integer := low_local;
  constant c_slice_left : integer := slice_left;
  constant c_short_and : boolean := short_and(0);
  constant c_short_or : boolean := short_or(0);
  constant c_via_default : natural := via_default;
  constant c_in_out : bit_vector := in_out;
  constant c_reach : bit_vector := reach;
end package;
