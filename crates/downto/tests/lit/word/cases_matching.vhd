-- A matching case statement or selected assignment compares by the predefined `?=`: a
-- `'-'` in a choice stands for each value, `'0'` and `'L'` for both of them, and so do `'1'`
-- and `'H'`. Other metavalues of the selector are left to `others`. In an ordinary case
-- statement a `'-'` is a value like any other. An execution with `'-'` in the selector is an
-- error, so no condition of the kind may be evaluated where the source does not (WS-4,
-- WS-5, WS-9, LRM 9.2.3, 10.5.4, 10.9).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign q(0) : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: case? v, "1--" (0 to 2): a, "01-" (0 to 2) | "001" (0 to 2): b, others: '0'
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: assign q(1) : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: case v, "1--" (0 to 2): a, others: b
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: latch q(2) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: case? a, '1': true, others: false
-- CHECK-NEXT: data: b
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 3, 4
-- CHECK-NEXT: item 3: register q(3) : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': case? w, "00" (0 to 1): a, "10" (0 to 1) | "11" (0 to 1): b, others: hold
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: item 4: register q(4) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': case? t, '1': a, '0': b
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 5, 6
-- CHECK-NEXT: item 5: assign q(5) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: item 6: assign q(6) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: c
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the selector of the case statement has a value that is an error there (LRM 10.9)
-- CHECK-NEXT: without item: q(7)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (clock) at t.vhd:{{[0-9.]+}}: an edge gives q(8) another value than the asynchronous branch does whose condition holds
-- CHECK-NEXT: without item: q(8)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 7
-- CHECK-NEXT: item 7: register q(9) : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: async case b, '1': true, others: false: '0'
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': '0'
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: sources of q: item 0, item 1, item 2, item 3, item 4, item 5, item 6, item 7, process 5, process 6; elements resolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of q(7) has no item: the selector of the case statement has a value that is an error there (LRM 10.9) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0712]: the driver of q(8) has no item: an edge gives q(8) another value than the asynchronous branch does whose condition holds (in work.top(rtl))
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a, b, c, en : in std_logic; v : in std_logic_vector(2 downto 0); t : in bit; w : in bit_vector(1 downto 0);
        q : out std_logic_vector(0 to 9));
end entity;
architecture rtl of top is
begin
  process (all) begin
    case? v is
      when "1--" => q(0) <= a;
      when "01-" | "001" => q(0) <= b;
      when others => q(0) <= '0';
    end case?;
  end process;
  process (all) begin
    case v is
      when "1--" => q(1) <= a;
      when others => q(1) <= b;
    end case;
  end process;
  -- A scalar, with a value that is kept.
  process (all) begin
    case? a is
      when '1' => q(2) <= b;
      when others => null;
    end case?;
  end process;
  process (c) begin
    if rising_edge(c) then
      case? w is
        when "00" => q(3) <= a;
        when "10" | "11" => q(3) <= b;
        when others => null;
      end case?;
      with t select? q(4) <= a when '1', b when '0';
    end if;
  end process;
  -- Values that are known: 'H' is one of '1', and 'X' of no choice.
  process (all)
    variable x, y : std_logic_vector(1 downto 0);
  begin
    x := "HL";
    y := "X1";
    case? x is
      when "10" => q(5) <= a;
      when others => q(5) <= b;
    end case?;
    case? y is
      when "01" | "11" => q(6) <= a;
      when "-0" => q(6) <= b;
      when others => q(6) <= c;
    end case?;
  end process;
  -- Known to be an error.
  process (all)
    variable x : std_logic_vector(1 downto 0);
  begin
    x := "1-";
    case? x is
      when "1-" => q(7) <= a;
      when others => q(7) <= b;
    end case?;
  end process;
  -- The item would compare `b` at an edge, where the source does not.
  process (all) begin
    if rising_edge(c) then
      q(8) <= '0';
    else
      case? b is
        when '1' => q(8) <= '0';
        when others => null;
      end case?;
    end if;
  end process;
  process (all) begin
    if rising_edge(c) then
      q(9) <= '0';
    else
      case b is
        when '1' => q(9) <= '0';
        when others => null;
      end case;
    end if;
  end process;
end architecture;
