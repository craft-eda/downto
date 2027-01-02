-- Each part of a driver that is assigned alone has its own item, so that a level
-- can store one and compute the next. An index that is not static keeps the other
-- elements (WS-5, WS-8).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
-- CHECK-NEXT: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: expr 8 : type 9 = (en = '1')
-- CHECK-NEXT: expr 22 : type 9 = (en = '1')
-- CHECK-NEXT: expr 23 : type 9 = (b = '1')
-- CHECK-NEXT: expr 28 : type 12 = (a, v(1 downto 0))
-- CHECK-NEXT: expr 30 : type 5 = expr 28.g
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0, 1
-- CHECK-NEXT: item 0: assign x(3 downto 2) : type 7, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: v(3 downto 2)
-- CHECK-NEXT: item 1: latch x(1 downto 0) : type 5, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: v(1 downto 0)
-- CHECK-NEXT: initial: (0, 0) (1 downto 0), default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2, 3
-- CHECK-NEXT: item 2: latch y(3) : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: expr 8
-- CHECK-NEXT: data: a
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: item 3: latch y(2 downto 0) : type 10, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: expr 8
-- CHECK-NEXT: data: v(2 downto 0)
-- CHECK-NEXT: initial: (0, 0, 0) (2 downto 0), default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 4
-- CHECK-NEXT: item 4: latch z : type 4, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: hold with (i) => a
-- CHECK-NEXT: initial: (0, 0, 0, 0) (3 downto 0), default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 5, 6, 7
-- CHECK-NEXT: item 5: assign r.f : type 0, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select expr 22: b, expr 23: expr 28.f, else b
-- CHECK-NEXT: item 6: latch r.g(1) : type 3, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: select expr 22: true, expr 23: true, else false
-- CHECK-NEXT: data: select expr 22: a, else expr 30(1)
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: item 7: latch r.g(0 downto 0) : type 13, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: select expr 22: false, expr 23: true, else false
-- CHECK-NEXT: data: expr 30(0 downto 0)
-- CHECK-NEXT: initial: (0) (0 downto 0), default
-- CHECK-NEXT: sources of x: item 0, item 1; elements resolved
-- CHECK-NEXT: sources of y: item 2, item 3; elements resolved
-- CHECK-NEXT: sources of z: item 4; elements resolved
-- CHECK-NEXT: sources of r: item 5, item 6, item 7; fields (resolved, elements resolved)
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a, b, en : in std_logic; i : in integer range 0 to 3; v : in std_logic_vector(3 downto 0);
        x, y, z : out std_logic_vector(3 downto 0));
end entity;
architecture rtl of top is
  type pair is record
    f : std_logic;
    g : std_logic_vector(1 downto 0);
  end record;
  signal r : pair;
  alias back : std_logic_vector(0 to 3) is y;
begin
  process (all) begin
    x(3 downto 2) <= v(3 downto 2);
    if en = '1' then
      x(1 downto 0) <= v(1 downto 0);
    end if;
  end process;
  process (all) begin
    if en = '1' then
      back(0) <= a;
      y(2 downto 0) <= v(2 downto 0);
    end if;
  end process;
  process (all) begin
    if en = '1' then
      z(i) <= a;
    end if;
  end process;
  process (all) begin
    r.f <= b;
    if en = '1' then
      r.g(1) <= a;
    elsif b = '1' then
      r <= (a, v(1 downto 0));
    end if;
  end process;
end architecture;
