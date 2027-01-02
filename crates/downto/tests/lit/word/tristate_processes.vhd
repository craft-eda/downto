-- A process that leaves 'Z' in a driver on some paths is a three-state driver, also
-- where the value comes by way of a variable, a function, a procedure, an alias or a
-- loop. The last assignment decides (WS-10, LRM 10.5.2.2, 16.8.2.4.10).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: expr 6 : type 7 = (en = '1')
-- CHECK-NEXT: process p0 in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: tristate s(0) : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: a
-- CHECK-NEXT: off: 'Z'
-- CHECK-NEXT: process p1 in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: tristate s(1) : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: select expr 6: (oe = '1'), else true
-- CHECK-NEXT: data: select expr 6: a, else b
-- CHECK-NEXT: off: 'Z'
-- CHECK-NEXT: process p2 in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: tristate s(2) : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: case i, 0: true, 1: false, 2: (en = '1'), others: true
-- CHECK-NEXT: data: case i, 0: a, 2: b, others: '0'
-- CHECK-NEXT: off: 'Z'
-- CHECK-NEXT: process p3 in block 0 at t.vhd:{{[0-9.]+}}: items 3
-- CHECK-NEXT: item 3: tristate s(3) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: b
-- CHECK-NEXT: off: 'Z'
-- CHECK-NEXT: process p4 in block 0 at t.vhd:{{[0-9.]+}}: items 4
-- CHECK-NEXT: item 4: tristate s(4) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: ieee.std_logic_1164."and"[ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](a, b)
-- CHECK-NEXT: off: 'Z'
-- CHECK-NEXT: process p5 in block 0 at t.vhd:{{[0-9.]+}}: items 5
-- CHECK-NEXT: item 5: tristate s(5) : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (oe = '1')
-- CHECK-NEXT: data: a
-- CHECK-NEXT: off: 'Z'
-- CHECK-NEXT: process p6 in block 0 at t.vhd:{{[0-9.]+}}: items 6
-- CHECK-NEXT: item 6: tristate s(6) : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: select (oe = '1'): false, else true
-- CHECK-NEXT: data: a
-- CHECK-NEXT: off: 'Z'
-- CHECK-NEXT: process p7 in block 0 at t.vhd:{{[0-9.]+}}: items 7
-- CHECK-NEXT: item 7: tristate s(7) : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: select (en = '1'): false, else true
-- CHECK-NEXT: data: a
-- CHECK-NEXT: off: 'Z'
-- CHECK-NEXT: process p8 in block 0 at t.vhd:{{[0-9.]+}}: items 8, 9, 10, 11
-- CHECK-NEXT: item 8: tristate v(3) : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (d(3) = '0')
-- CHECK-NEXT: data: '0'
-- CHECK-NEXT: off: 'Z'
-- CHECK-NEXT: item 9: tristate v(2) : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (d(2) = '0')
-- CHECK-NEXT: data: '0'
-- CHECK-NEXT: off: 'Z'
-- CHECK-NEXT: item 10: tristate v(1) : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (d(1) = '0')
-- CHECK-NEXT: data: '0'
-- CHECK-NEXT: off: 'Z'
-- CHECK-NEXT: item 11: tristate v(0) : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (d(0) = '0')
-- CHECK-NEXT: data: '0'
-- CHECK-NEXT: off: 'Z'
-- CHECK-NEXT: process p9 in block 0 at t.vhd:{{[0-9.]+}}: items 12
-- CHECK-NEXT: item 12: tristate w : type 3, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: select (i = 3): true, else (select (i = 2): true, else (select (i = 1): true, else (i = 0)))
-- CHECK-NEXT: data: d
-- CHECK-NEXT: off: 'Z'
-- CHECK-NEXT: sources of s: item 0, item 1, item 2, item 3, item 4, item 5, item 6, item 7; elements resolved
-- CHECK-NEXT: sources of v: item 8, item 9, item 10, item 11; elements resolved
-- CHECK-NEXT: sources of w: item 12; elements resolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (
    a, b, en, oe : in std_logic;
    d, e : in std_logic_vector(3 downto 0);
    i : in integer range 0 to 3;
    s : out std_logic_vector(0 to 7);
    v, w : out std_logic_vector(3 downto 0)
  );
end entity;
architecture rtl of top is
  function gate(x, c : std_logic) return std_logic is
  begin
    if c = '1' then return x; end if;
    return 'Z';
  end function;
  procedure drive(signal y : out std_logic; x, c : in std_logic) is
  begin
    y <= 'Z';
    if c = '1' then y <= x; end if;
  end procedure;
begin
  p0 : process (all) begin
    if en = '1' then s(0) <= a; else s(0) <= 'Z'; end if;
  end process;
  p1 : process (all) begin
    s(1) <= 'Z';
    if en = '1' then
      if oe = '1' then s(1) <= a; end if;
    else
      s(1) <= b;
    end if;
  end process;
  p2 : process (all) begin
    case i is
      when 0 => s(2) <= a;
      when 1 => s(2) <= 'Z';
      when 2 => if en = '1' then s(2) <= b; else s(2) <= 'Z'; end if;
      when others => s(2) <= '0';
    end case;
  end process;
  p3 : process (all)
    variable n : std_logic;
  begin
    n := 'Z';
    if en = '1' then n := b; end if;
    s(3) <= n;
  end process;
  p4 : process (all) begin s(4) <= gate(a and b, en); end process;
  p5 : process (all) begin drive(s(5), a, oe); end process;
  p6 : process (all)
    alias k : std_logic is s(6);
  begin
    k <= a;
    if oe = '1' then k <= 'Z'; end if;
  end process;
  p7 : process begin
    if en = '1' then s(7) <= 'Z'; else s(7) <= a; end if;
    wait on en, a;
  end process;
  p8 : process (all) begin
    for k in v'range loop
      if d(k) = '0' then v(k) <= '0'; else v(k) <= 'Z'; end if;
    end loop;
  end process;
  p9 : process (all) begin
    w <= (others => 'Z');
    for k in 0 to 3 loop
      if i = k then w <= d; end if;
    end loop;
  end process;
end architecture;
