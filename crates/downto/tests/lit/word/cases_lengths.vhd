-- A case statement whose selector has another length than its choices is an error where it
-- is executed, so an item compares them only where the source does (WS-5, WS-7, WS-9, LRM 10.9).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: register q(0) : type 1, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: async case v(0 downto 0), "1" (0 to 0): true, others: false: '0'
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': '0'
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (clock) at t.vhd:{{[0-9.]+}}: an edge gives q(1) another value than the asynchronous branch does whose condition holds
-- CHECK-NEXT: without item: q(1)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: assign q(2) : type 1, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: case v(1 downto 0), "1" (0 to 0): '0', others: a
-- CHECK-NEXT: sources of q: item 0, item 1, process 1; elements resolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0712]: the driver of q(1) has no item: an edge gives q(1) another value than the asynchronous branch does whose condition holds (in work.top(rtl))
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (v : in std_logic_vector(1 downto 0); a, c : in std_logic; q : out std_logic_vector(0 to 2));
end entity;
architecture rtl of top is
begin
  -- The first iteration has one element, as the choice has.
  process (all) begin
    if rising_edge(c) then
      q(0) <= '0';
    else
      for k in 0 to 0 loop
        case v(k downto 0) is
          when "1" => q(0) <= '0';
          when others => null;
        end case;
      end loop;
    end if;
  end process;
  process (all) begin
    if rising_edge(c) then
      q(1) <= '0';
    else
      for k in 1 to 1 loop
        case v(k downto 0) is
          when "1" => q(1) <= '0';
          when others => null;
        end case;
      end loop;
    end if;
  end process;
  process (all) begin
    for k in 1 to 1 loop
      case v(k downto 0) is
        when "1" => q(2) <= '0';
        when others => q(2) <= a;
      end case;
    end loop;
  end process;
end architecture;
