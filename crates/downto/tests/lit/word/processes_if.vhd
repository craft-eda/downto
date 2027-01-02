-- A process that assigns its targets on every path has an item for each. An if
-- statement is a `select` with the conditions in the order of the source, and a
-- default assignment before it is the value of the paths that assign nothing. A
-- condition with a value known at elaboration decides at once (WS-5, WS-6, LRM
-- 10.5, 10.8, RTL 6.4).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: expr 8 : type 3 = (c = '1')
-- CHECK-NEXT: expr 10 : type 3 = (d = '1')
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign q : type 1, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (c = '1'): b, else a
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1, 2
-- CHECK-NEXT: item 1: assign r : type 1, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select expr 8: a, expr 10: '0', else 'X'
-- CHECK-NEXT: item 2: assign s : type 1, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select expr 8: b, expr 10: a, else ieee.std_logic_1164."not"[ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](a)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 3
-- CHECK-NEXT: item 3: assign t : type 1, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (a = '1'): (select (b = '1'): c, (c = '1'): '0', else d), else '0'
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 4
-- CHECK-NEXT: item 4: assign u : type 1, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (c = '1'): d, else a
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 5, 6
-- CHECK-NEXT: item 5: assign v : type 1, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select ieee.std_logic_1164."??"[ieee.std_logic_1164.std_ulogic return std.standard.boolean](a): c, else d
-- CHECK-NEXT: item 6: assign w : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: d
-- CHECK-NEXT: sources of q: item 0; resolved
-- CHECK-NEXT: sources of r: item 1; resolved
-- CHECK-NEXT: sources of s: item 2; resolved
-- CHECK-NEXT: sources of t: item 3; resolved
-- CHECK-NEXT: sources of u: item 4; resolved
-- CHECK-NEXT: sources of v: item 5; resolved
-- CHECK-NEXT: sources of w: item 6; resolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  generic (fast : boolean := false);
  port (a, b, c, d : in std_logic; q, r, s, t, u, v, w : out std_logic);
end entity;
architecture rtl of top is
begin
  -- A default.
  process (a, b, c) begin
    q <= a;
    if c = '1' then
      q <= b;
    end if;
  end process;
  -- Every branch, for several targets.
  process (all) begin
    if c = '1' then
      r <= a;
      s <= b;
    elsif d = '1' then
      s <= a;
      r <= '0';
    else
      r <= 'X';
      s <= not a;
    end if;
  end process;
  -- A default inside and an empty branch.
  process (all) begin
    t <= '0';
    if a = '1' then
      if b = '1' then
        t <= c;
      elsif c = '1' then
        null;
      else
        t <= d;
      end if;
    end if;
  end process;
  -- Conditions that are static.
  process (all) begin
    if fast then
      u <= a;
    elsif not fast then
      u <= b;
      if c = '1' then
        u <= d;
      elsif true then
        u <= a;
      else
        u <= c;
      end if;
    end if;
  end process;
  -- The last assignment on each path counts.
  process (all) begin
    if a then
      v <= b;
      v <= c;
    else
      v <= d;
    end if;
    w <= a;
    if b then
      w <= b;
    end if;
    w <= d;
  end process;
end architecture;
