-- Parts of guarded signals: each part has the kind of its signal, and a composite that
-- is resolved as a whole keeps its value where all its elements have one process as
-- their source. A loop and an aggregate as the target give a driver for each part
-- (WS-10, LRM 6.4.2.3, 14.7.3.2).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: expr 24 : type 8 = (en = '1')
-- CHECK-NEXT: expr 59 : type 8 = (en = '1')
-- CHECK-NEXT: expr 63 : type 12 = type 12'((d & e))
-- CHECK-NEXT: process p1 in block 0 at t.vhd:{{[0-9.]+}}: items 0, 1, 2, 3
-- CHECK-NEXT: item 0: tristate vb(3) : type 3, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (v(3) = '1')
-- CHECK-NEXT: data: d
-- CHECK-NEXT: off: null
-- CHECK-NEXT: item 1: tristate vb(2) : type 3, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (v(2) = '1')
-- CHECK-NEXT: data: d
-- CHECK-NEXT: off: null
-- CHECK-NEXT: item 2: tristate vb(1) : type 3, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (v(1) = '1')
-- CHECK-NEXT: data: d
-- CHECK-NEXT: off: null
-- CHECK-NEXT: item 3: tristate vb(0) : type 3, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (v(0) = '1')
-- CHECK-NEXT: data: d
-- CHECK-NEXT: off: null
-- CHECK-NEXT: process p2 in block 0 at t.vhd:{{[0-9.]+}}: items 4
-- CHECK-NEXT: item 4: latch vi : type 4, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: hold with (i) => d
-- CHECK-NEXT: initial: (0, 0, 0, 0) (3 downto 0), default
-- CHECK-NEXT: process p3 in block 0 at t.vhd:{{[0-9.]+}}: items 5, 6
-- CHECK-NEXT: item 5: latch split.a : type 0, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: expr 24
-- CHECK-NEXT: data: d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: item 6: latch split.b : type 0, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: expr 24
-- CHECK-NEXT: data: e
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 1 at t.vhd:{{[0-9.]+}}: items 7
-- CHECK-NEXT: item 7: latch alone : type 5, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: (d, e)
-- CHECK-NEXT: initial: (0, 0), default
-- CHECK-NEXT: process in block 1 at t.vhd:{{[0-9.]+}}: items 8
-- CHECK-NEXT: item 8: tristate twice : type 5, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: (d, e)
-- CHECK-NEXT: off: null
-- CHECK-NEXT: process in block 1 at t.vhd:{{[0-9.]+}}: items 9
-- CHECK-NEXT: item 9: tristate twice : type 5, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: (e, d)
-- CHECK-NEXT: off: null
-- CHECK-NEXT: process in block 1 at t.vhd:{{[0-9.]+}}: items 10
-- CHECK-NEXT: item 10: latch vk(3 downto 2) : type 11, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: v(1 downto 0) as type 11
-- CHECK-NEXT: initial: (0, 0) (3 downto 2), default
-- CHECK-NEXT: process in block 1 at t.vhd:{{[0-9.]+}}: items 11
-- CHECK-NEXT: item 11: latch vk(1 downto 0) : type 10, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: v(3 downto 2) as type 10
-- CHECK-NEXT: initial: (0, 0) (1 downto 0), default
-- CHECK-NEXT: process in block 1 at t.vhd:{{[0-9.]+}}: items 12, 13
-- CHECK-NEXT: item 12: tristate m : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: expr 59
-- CHECK-NEXT: data: expr 63(0)
-- CHECK-NEXT: off: null
-- CHECK-NEXT: item 13: tristate n : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: expr 59
-- CHECK-NEXT: data: expr 63(1)
-- CHECK-NEXT: off: null
-- CHECK-NEXT: not yet emitted: sources of signals (WS-10)
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (en, d, e : in std_logic; i : in integer range 0 to 3; v : in std_logic_vector(3 downto 0));
end entity;
architecture rtl of top is
  type pair is record a, b : std_logic; end record;
  type pairs is array (natural range <>) of pair;
  function first(x : pairs) return pair is
  begin
    return x(x'left);
  end function;
  signal alone, twice, split : first pair register;
  signal vb : std_logic_vector(3 downto 0) bus;
  signal vk, vi : std_logic_vector(3 downto 0) register;
  signal m, n : std_logic bus;
begin
  g : block (en = '1') is
  begin
    alone <= guarded (d, e);
    twice <= guarded (d, e);
    twice <= guarded (e, d);
    vk(3 downto 2) <= guarded v(1 downto 0);
    vk(1 downto 0) <= guarded v(3 downto 2);
    (m, n) <= guarded std_logic_vector'(d & e);
  end block;
  p1 : process (all) begin
    for j in vb'range loop
      if v(j) = '1' then vb(j) <= d; else vb(j) <= null; end if;
    end loop;
  end process;
  p2 : process (all) begin
    vi <= null;
    if en = '1' then vi(i) <= d; end if;
  end process;
  p3 : process (all) begin
    split.a <= null;
    split.b <= null;
    if en = '1' then split.a <= d; split.b <= e; end if;
  end process;
end architecture;
