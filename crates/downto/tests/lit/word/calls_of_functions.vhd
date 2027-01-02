-- A call of a function with a body is executed where it stands (WS-9, RTL 6.2.1.1):
-- a loop that a `return` leaves (LRM 10.13), a recursion that static values end, an
-- unconstrained parameter with the index range of its actual (LRM 5.3.2.2), named
-- association and defaults (LRM 6.5.7.1), overloads, local objects that begin anew
-- (LRM 14.6), an edge function of the user, and an impure function that reads the
-- variables of its process.
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
-- CHECK-NEXT: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: expr 53 : type 18 = v(3 downto 2) as type 18
-- CHECK-NEXT: expr 62 : type 18 = v(1 downto 0)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign n : type 5, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (v(3) = '1'): 3, (v(2) = '1'): 2, (v(1) = '1'): 1, (v(0) = '1'): 0, else -1
-- CHECK-NEXT: process assign in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: assign y(0) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (i > 1): b, else a
-- CHECK-NEXT: process defaults in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: assign y(1) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: process overload in block 0 at t.vhd:{{[0-9.]+}}: items 3
-- CHECK-NEXT: item 3: assign y(2) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: v((select (a = '1'): i, else 3))
-- CHECK-NEXT: process masked in block 0 at t.vhd:{{[0-9.]+}}: items 4
-- CHECK-NEXT: item 4: assign z : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: ieee.std_logic_1164."and"[ieee.std_logic_1164.std_ulogic_vector, ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic_vector](v, (select (0 = i): (3 => '0', 2 => '0', 1 => '0', 0 => '0'), (1 = i): (3 => '0', 2 => '0', 1 => '0', 0 => '1'), (2 = i): (3 => '0', 2 => '0', 1 => '1', 0 => '1'), (3 = i): (3 => '0', 2 => '1', 1 => '1', 0 => '1'), else (3 => '1', 2 => '1', 1 => '1', 0 => '1'))) as type 3
-- CHECK-NEXT: process recursive in block 0 at t.vhd:{{[0-9.]+}}: items 5
-- CHECK-NEXT: item 5: assign y(3) : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (((ieee.numeric_std.to_integer[ieee.numeric_std.unresolved_unsigned return std.standard.integer](expr 53(1 downto 1) as type 21 as type 22) + ieee.numeric_std.to_integer[ieee.numeric_std.unresolved_unsigned return std.standard.integer](expr 53(0 downto 0) as type 22)) + (ieee.numeric_std.to_integer[ieee.numeric_std.unresolved_unsigned return std.standard.integer](expr 62(1 downto 1) as type 21 as type 22) + ieee.numeric_std.to_integer[ieee.numeric_std.unresolved_unsigned return std.standard.integer](expr 62(0 downto 0) as type 22))) = 2): '1', else '0'
-- CHECK-NEXT: process edge in block 0 at t.vhd:{{[0-9.]+}}: items 6
-- CHECK-NEXT: item 6: register y(4) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' to '1': a
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process sized in block 0 at t.vhd:{{[0-9.]+}}: items 7
-- CHECK-NEXT: item 7: assign y(7) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: v(2)
-- CHECK-NEXT: process own in block 0 at t.vhd:{{[0-9.]+}}: items 8, 9
-- CHECK-NEXT: item 8: assign y(5) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: ieee.std_logic_1164."and"[ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](a, b)
-- CHECK-NEXT: item 9: assign y(6) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: ieee.std_logic_1164."and"[ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](ieee.std_logic_1164."not"[ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](a), b)
-- CHECK-NEXT: sources of n: item 0; unresolved
-- CHECK-NEXT: sources of y: item 1, item 2, item 3, item 5, item 6, item 7, item 8, item 9; elements resolved
-- CHECK-NEXT: sources of z: item 4; elements resolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
package p is
  function first(v : std_logic_vector) return integer;
  function count(v : std_logic_vector) return natural;
  function mask(n : natural) return std_logic_vector;
  function pick(a, b : std_logic; first : boolean := true) return std_logic;
  function pick(a, b : integer; first : boolean := true) return integer;
  function rises(signal c : std_logic) return boolean;
  function log2(n : positive) return natural;
end package;
package body p is
  function first(v : std_logic_vector) return integer is
  begin
    for i in v'range loop
      if v(i) = '1' then
        return i;
      end if;
    end loop;
    return -1;
  end function;
  -- The recursion halves the parameter, whose range is that of the actual.
  function count(v : std_logic_vector) return natural is
    constant n : natural := v'length;
    alias w : std_logic_vector(n - 1 downto 0) is v;
  begin
    if n = 1 then
      return to_integer(unsigned(w));
    end if;
    return count(w(n - 1 downto n / 2)) + count(w(n / 2 - 1 downto 0));
  end function;
  function mask(n : natural) return std_logic_vector is
    variable r : std_logic_vector(3 downto 0) := (others => '0');
  begin
    for i in r'reverse_range loop
      if i = n then
        return r;
      end if;
      r(i) := '1';
    end loop;
    return r;
  end function;
  function pick(a, b : std_logic; first : boolean := true) return std_logic is
  begin
    if first then
      return a;
    end if;
    return b;
  end function;
  function pick(a, b : integer; first : boolean := true) return integer is
  begin
    if first then
      return a;
    end if;
    return b;
  end function;
  function above(n, k : natural) return boolean is
  begin
    return 2 ** k < n;
  end function;
  -- The condition of a loop calls a function before each iteration.
  function log2(n : positive) return natural is
    variable k : natural := 0;
  begin
    while above(n, k) loop
      k := k + 1;
    end loop;
    return k;
  end function;
  function rises(signal c : std_logic) return boolean is
  begin
    return c'event and c = '1' and c'last_value = '0';
  end function;
end package body;
library ieee;
use ieee.std_logic_1164.all;
use work.p.all;
entity top is
  port (c, a, b : in std_logic; v : in std_logic_vector(3 downto 0); i : in integer range 0 to 3);
end entity;
architecture rtl of top is
  signal n : integer;
  signal y : std_logic_vector(0 to 7);
  signal z : std_logic_vector(3 downto 0);
begin
  n <= first(v);
  assign : process (all) begin y(0) <= pick(b => a, a => b, first => i > 1); end process;
  defaults : y(1) <= pick(a, b);
  overload : process (all) begin y(2) <= v(pick(i, 3, a = '1')); end process;
  masked : process (all) begin z <= v and mask(i); end process;
  recursive : process (all) begin if count(v) = 2 then y(3) <= '1'; else y(3) <= '0'; end if; end process;
  edge : process (c) begin if rises(c) then y(4) <= a; end if; end process;
  sized : process (all)
    variable k : positive;
  begin
    k := v'length;
    y(7) <= v(log2(k));
  end process;
  own : process (all)
    variable x : std_logic;
    impure function both return std_logic is
      variable t : std_logic := x;
    begin
      t := t and b;
      return t;
    end function;
  begin
    x := a;
    y(5) <= both;
    x := not a;
    y(6) <= both;
  end process;
end architecture;
