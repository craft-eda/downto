-- A parameter whose subtype leaves the index range open has the index range of its
-- actual (LRM 5.3.2.2), which is known for a predefined operation (LRM 9.2), an
-- aggregate (LRM 9.3.3.3), a literal (LRM 9.3.2), a conversion (LRM 9.3.6), a call
-- of a function of an IEEE package (from its body) and one of a function of the
-- user. The attributes of it are then static values (LRM 16.2.3).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign n(0) : type 10, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 904
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: assign n(1) : type 10, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 705
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: assign n(2) : type 10, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 904
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 3
-- CHECK-NEXT: item 3: assign n(3) : type 10, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 904
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 4
-- CHECK-NEXT: item 4: assign n(4) : type 10, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 10006
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 5
-- CHECK-NEXT: item 5: assign n(5) : type 10, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 10005
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 6
-- CHECK-NEXT: item 6: assign n(6) : type 10, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 10002
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 7
-- CHECK-NEXT: item 7: assign n(7) : type 10, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 10809
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 8
-- CHECK-NEXT: item 8: assign n(8) : type 10, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 904
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 9
-- CHECK-NEXT: item 9: assign n(9) : type 10, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 10002
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 10
-- CHECK-NEXT: item 10: assign n(10) : type 10, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 2
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 11
-- CHECK-NEXT: item 11: assign n(11) : type 10, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 904
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 12
-- CHECK-NEXT: item 12: assign n(12) : type 10, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 10003
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 13
-- CHECK-NEXT: item 13: assign n(13) : type 10, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 104
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 14
-- CHECK-NEXT: item 14: assign n(14) : type 10, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 10108
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 15
-- CHECK-NEXT: item 15: assign n(15) : type 10, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 10108
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 16
-- CHECK-NEXT: item 16: assign n(16) : type 10, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 10108
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 17
-- CHECK-NEXT: item 17: assign n(17) : type 10, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 10108
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 18
-- CHECK-NEXT: item 18: assign n(18) : type 10, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 500
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 19
-- CHECK-NEXT: item 19: assign n(19) : type 10, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 10108
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 20
-- CHECK-NEXT: item 20: assign n(20) : type 10, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 500
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 21
-- CHECK-NEXT: item 21: assign n(21) : type 10, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 700
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 22
-- CHECK-NEXT: item 22: assign n(22) : type 10, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 300
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 23
-- CHECK-NEXT: item 23: assign n(23) : type 10, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 401
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 24
-- CHECK-NEXT: item 24: assign n(24) : type 10, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 300
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 25
-- CHECK-NEXT: item 25: assign n(25) : type 10, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 400
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 26
-- CHECK-NEXT: item 26: assign n(26) : type 10, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 100
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 27
-- CHECK-NEXT: item 27: assign n(27) : type 10, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 3004
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 28
-- CHECK-NEXT: item 28: assign n(28) : type 10, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 3004
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 29
-- CHECK-NEXT: item 29: assign n(29) : type 10, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 3064
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 30
-- CHECK-NEXT: item 30: assign n(30) : type 10, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 3064
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 31
-- CHECK-NEXT: item 31: assign n(31) : type 10, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 10003
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 32
-- CHECK-NEXT: item 32: assign o(0) : type 10, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 10031
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 33
-- CHECK-NEXT: item 33: assign o(1) : type 10, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 5
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 34
-- CHECK-NEXT: item 34: assign o(2) : type 10, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 8
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 35, 36
-- CHECK-NEXT: item 35: assign o(3) : type 10, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 4
-- CHECK-NEXT: item 36: assign o(4) : type 10, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 3
-- CHECK-NEXT: sources of n: item 0, item 1, item 2, item 3, item 4, item 5, item 6, item 7, item 8, item 9, item 10, item 11, item 12, item 13, item 14, item 15, item 16, item 17, item 18, item 19, item 20, item 21, item 22, item 23, item 24, item 25, item 26, item 27, item 28, item 29, item 30, item 31; unresolved
-- CHECK-NEXT: sources of o: item 32, item 33, item 34, item 35, item 36; unresolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
package p is
  type state is (idle, load, run, stop);
  type marks is array (state range <>) of bit;
  type weights is array (positive range <>) of bit;
  function ends(d : bit_vector) return integer;
  function ends(d : std_ulogic_vector) return integer;
  function ends(d : unsigned) return integer;
  function ends(d : signed) return integer;
  function ends(d : marks) return integer;
  function ends(d : weights) return integer;
  function ends(d : string) return integer;
  function twice(d : std_ulogic_vector) return std_ulogic_vector;
end package;
package body p is
  -- Each bound has two digits of the result, and a range with `to` the first one.
  function ends(d : bit_vector) return integer is
    constant up : integer := boolean'pos(d'ascending);
  begin
    return 10000 * up + 100 * d'left + d'right;
  end function;
  function ends(d : std_ulogic_vector) return integer is
    constant up : integer := boolean'pos(d'ascending);
  begin
    return 10000 * up + 100 * d'left + d'right;
  end function;
  function ends(d : unsigned) return integer is
  begin
    return 100 * d'high + d'low;
  end function;
  function ends(d : signed) return integer is
  begin
    return 1000 * d'left + 10 * d'right + d'length(1);
  end function;
  function ends(d : marks) return integer is
  begin
    return 100 * state'pos(d'left) + state'pos(d'right);
  end function;
  function ends(d : weights) return integer is
  begin
    return 100 * d'left + d'right;
  end function;
  function ends(d : string) return integer is
  begin
    return 100 * d'left + d'right;
  end function;
  function twice(d : std_ulogic_vector) return std_ulogic_vector is
  begin
    return d & d;
  end function;
end package body;
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.p.all;
entity top is
  port (a, b : in std_ulogic_vector(7 downto 0); c : in std_ulogic;
        u, v : in unsigned(5 downto 2); s : in signed(3 to 6);
        x, y : in bit_vector(9 downto 4); z : in bit; m : in marks(load to stop);
        i : in integer range 0 to 7; n : out integer_vector(0 to 31);
        o : out integer_vector(0 to 15));
end entity;
architecture rtl of top is
begin
  -- LRM 9.2.2: the left operand, or the only array.
  n(0) <= ends(x and y);
  n(1) <= ends(z or x(7 downto 5));
  n(2) <= ends(not x);
  -- LRM 9.2.4, 9.2.5.
  n(3) <= ends(x sll i);
  n(4) <= ends((x and y) & z);
  n(5) <= ends((x(4 downto 5) xor y(4 downto 5)) & (x and y));
  -- LRM 9.3.3.3: by position, and by choices in the direction of the index subtype.
  n(6) <= ends(bit_vector'(z, x(4), not z));
  n(7) <= ends(bit_vector'(9 => z, 8 => x(4)));
  -- LRM 9.3.5, 9.3.6.
  n(8) <= ends(bit_vector'(x nor y));
  n(9) <= ends(bit_vector(marks'(m and m)));
  n(10) <= ends(marks(x(7 downto 5) and y(7 downto 5)));
  n(11) <= ends(weights(bit_vector'(x nand y)));
  -- LRM 9.3.2.
  n(12) <= ends(bit_vector'("0011"));
  n(13) <= ends(string'("word"));
  -- The bodies of std_logic_1164.
  n(14) <= ends(a and b);
  n(15) <= ends(not a);
  n(16) <= ends(c and a);
  n(17) <= ends(to_x01(a));
  n(18) <= ends(to_stdulogicvector(x));
  n(19) <= ends(a srl i);
  -- The bodies of numeric_std.
  n(20) <= ends(u + resize(v, 6));
  n(21) <= ends(u * v);
  n(22) <= ends(u + 1);
  n(23) <= ends(c and u);
  n(24) <= ends(std_ulogic_vector(u + v));
  n(25) <= ends(to_unsigned(i, 5));
  n(26) <= ends(u mod resize(v, 2));
  n(27) <= ends(-s);
  n(28) <= ends(shift_right(s, 1));
  -- No distance, and so the argument itself.
  n(29) <= ends(shift_right(s, 0));
  n(30) <= ends(s);
  -- The results of functions with a body.
  n(31) <= ends(twice(a(1 downto 0)));
  o(0) <= ends(twice(twice(a) and twice(b)));
  -- Without a call of a function with a body.
  o(1) <= to_unsigned(i, 5)'length;
  o(2) <= "and"(a, b)'right;
  process (all)
  begin
    o(3) <= shift_right(s, i)'length;
    o(4) <= twice(a(1 downto 0))'high;
  end process;
end architecture;
