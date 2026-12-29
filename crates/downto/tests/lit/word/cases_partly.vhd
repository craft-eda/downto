-- A condition or value for some alternatives of a case statement has `others` for the
-- rest, also where the last alternative of the source has choices of its own (WS-8, WS-9, LRM 10.9).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign q(2) : type 3, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: case i, 0: a, 1: b, 2 to 3: b
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: latch q(0) : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: case i, 0: true, others: false
-- CHECK-NEXT: data: a
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: assign q(1) : type 3, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: case i, 0: b, 1: (select (en = '1'): a, else b), 2 to 3: '1'
-- CHECK-NEXT: sources of q: item 0, item 1, item 2; elements resolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a, b, en : in std_logic; i : in integer range 0 to 3; q : out std_logic_vector(0 to 2));
end entity;
architecture rtl of top is
begin
  process (all) begin
    case i is
      when 0 => q(2) <= a;
      when 1 => q(2) <= b;
      when 2 to 3 => q(2) <= b;
    end case;
  end process;
  process (all) begin
    case i is
      when 0 => q(0) <= a;
      when 1 => null;
      when 2 to 3 => null;
    end case;
  end process;
  process (all) begin
    q(1) <= b;
    case i is
      when 0 => null;
      when 1 => if en = '1' then q(1) <= a; end if;
      when 2 to 3 => q(1) <= '1';
    end case;
  end process;
end architecture;
