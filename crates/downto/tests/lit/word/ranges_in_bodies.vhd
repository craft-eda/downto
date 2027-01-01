-- The index range of an actual that is an expression is a range of a loop (LRM 10.10),
-- of a choice in an aggregate (LRM 9.3.3.3), of a slice (LRM 8.5) and of an alias
-- (LRM 6.6.2) in the body. A variable parameter keeps the index range of its actual
-- when a value of another one is assigned to it (LRM 10.6.2.1).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign q : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: ieee.std_logic_1164."or"[ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](ieee.std_logic_1164."or"[ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](ieee.std_logic_1164."or"[ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](ieee.std_logic_1164."or"[ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic]('0', expr 3(1)), expr 3(2)), expr 3(3)), expr 3(4))
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: assign r : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (x & y)(7)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: assign f : type 6, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: ((x xor y) = "0000" (0 to 3))
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 3
-- CHECK-NEXT: item 3: assign z : type 7, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (select (false or (i > 2)): "00000000" (7 downto 0), else "00000000" (7 downto 0) with (2 downto 0) => (x(2 downto 0) and y(2 downto 0)) with (i) => '1') as type 7
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 4
-- CHECK-NEXT: item 4: assign w : type 4, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (expr 45(1) & expr 45(4 downto 2)) as type 4
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 5
-- CHECK-NEXT: item 5: assign t : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: x(3 downto 2)(2)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 6, 7
-- CHECK-NEXT: item 6: assign p : type 4, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (3 downto 2 => (x(1) & y(1)) as type 13, 1 downto 0 => (x(0) & y(0)) as type 24)
-- CHECK-NEXT: item 7: assign n : type 8, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 3
-- CHECK-NEXT: sources of q: item 0; unresolved
-- CHECK-NEXT: sources of r: item 1; unresolved
-- CHECK-NEXT: sources of t: item 5; unresolved
-- CHECK-NEXT: sources of f: item 2; unresolved
-- CHECK-NEXT: sources of z: item 3; unresolved
-- CHECK-NEXT: sources of w: item 4; unresolved
-- CHECK-NEXT: sources of p: item 6; unresolved
-- CHECK-NEXT: sources of n: item 7; unresolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
package p is
  function any(d : std_ulogic_vector) return std_ulogic;
  function last(d : bit_vector) return bit;
  function none(d : bit_vector) return boolean;
  function only(d : bit_vector; i : natural) return bit_vector;
  function flip(d : bit_vector) return bit_vector;
  procedure low(signal d : in bit_vector; variable q : out bit);
  procedure put(variable v : inout bit_vector; variable n : out integer; d : in bit_vector);
end package;
package body p is
  function any(d : std_ulogic_vector) return std_ulogic is
    variable v : std_ulogic := '0';
  begin
    for i in d'range loop
      v := v or d(i);
    end loop;
    return v;
  end function;
  function last(d : bit_vector) return bit is
  begin
    for i in d'reverse_range loop
      return d(i);
    end loop;
    return '0';
  end function;
  function none(d : bit_vector) return boolean is
  begin
    return d = (d'range => '0');
  end function;
  function only(d : bit_vector; i : natural) return bit_vector is
    variable v : bit_vector(7 downto 0) := (others => '0');
  begin
    if d'length = 0 or i > d'high then
      return v;
    end if;
    v(d'range) := d;
    v(i) := '1';
    return v;
  end function;
  function flip(d : bit_vector) return bit_vector is
    alias e : bit_vector(d'length downto 1) is d;
  begin
    return e(d'low + 1) & e(d'length downto d'low + 2);
  end function;
  procedure low(signal d : in bit_vector; variable q : out bit) is
  begin
    q := d(d'low);
  end procedure;
  procedure put(variable v : inout bit_vector; variable n : out integer; d : in bit_vector) is
  begin
    v := d;
    n := v'left;
  end procedure;
end package body;
library ieee;
use ieee.std_logic_1164.all;
use work.p.all;
entity top is
  port (a, b : in std_ulogic_vector(3 downto 0); x, y : in bit_vector(3 downto 0);
        i : in integer range 0 to 3; q : out std_ulogic; r, t : out bit; f : out boolean;
        z : out bit_vector(7 downto 0); w, p : out bit_vector(3 downto 0); n : out integer);
end entity;
architecture rtl of top is
begin
  q <= any(a and b);
  r <= last(x & y);
  f <= none(x xor y);
  z <= only(x(2 downto 0) and y(2 downto 0), i);
  w <= flip(not x);
  process (all)
    variable v : bit;
  begin
    low(x(3 downto 2), v);
    t <= v;
  end process;
  process (all)
    variable v : bit_vector(3 downto 0);
    variable m : integer;
  begin
    for j in 0 to 1 loop
      put(v(2 * j + 1 downto 2 * j), m, x(j) & y(j));
    end loop;
    p <= v;
    n <= m;
  end process;
end architecture;
