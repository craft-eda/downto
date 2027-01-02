-- The value of an operation on static values is the one that the source gives: `mod` has
-- the sign of its right operand and `rem` that of its left one, `and` and `or` of BOOLEAN leave
-- out a right operand that does not count, and a case statement with ranges as choices has
-- the alternative of the value. A value outside the subtype of a qualified expression is an
-- error, so such an expression stays as it is (WS-9, LRM 9.2.2, 9.2.7, 9.3.5, 10.9).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: expr 4 : type 1 = a(1)
-- CHECK-NEXT: expr 5 : type 1 = a(0)
-- CHECK-NEXT: expr 7 : type 1 = a(2)
-- CHECK-NEXT: expr 8 : type 1 = a(3)
-- CHECK-NEXT: expr 18 : type 1 = select (a(1) = '1'): b, else '0'
-- CHECK-NEXT: expr 25 : type 1 = select (a(2) = '1'): b, else '0'
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0, 1, 2, 3, 4, 5, 6, 7
-- CHECK-NEXT: item 0: assign q(3) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 5
-- CHECK-NEXT: item 1: assign q(2) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 8
-- CHECK-NEXT: item 2: assign q(1) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 7
-- CHECK-NEXT: item 3: assign q(0) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 4
-- CHECK-NEXT: item 4: assign r(3) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 8
-- CHECK-NEXT: item 5: assign r(2) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 7
-- CHECK-NEXT: item 6: assign r(1) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 4
-- CHECK-NEXT: item 7: assign r(0) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 5
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 8, 9, 10, 11, 12, 13, 14, 15
-- CHECK-NEXT: item 8: assign s(3) : type 1, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 25
-- CHECK-NEXT: item 9: assign s(2) : type 1, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 18
-- CHECK-NEXT: item 10: assign s(1) : type 1, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (a(0) = '1'): b, else '0'
-- CHECK-NEXT: item 11: assign s(0) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: '0'
-- CHECK-NEXT: item 12: assign t(3) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: b
-- CHECK-NEXT: item 13: assign t(2) : type 1, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (a(3) = '1'): b, else '0'
-- CHECK-NEXT: item 14: assign t(1) : type 1, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 25
-- CHECK-NEXT: item 15: assign t(0) : type 1, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 18
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 16, 17, 18, 19
-- CHECK-NEXT: item 16: assign o(3) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: b
-- CHECK-NEXT: item 17: assign o(2) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a(2)
-- CHECK-NEXT: item 18: assign o(1) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a(1)
-- CHECK-NEXT: item 19: assign o(0) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: c
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 20
-- CHECK-NEXT: item 20: assign z : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (type 0'(-1) = 0): a(0), else a(1)
-- CHECK-NEXT: sources of q: item 0, item 1, item 2, item 3; elements resolved
-- CHECK-NEXT: sources of r: item 4, item 5, item 6, item 7; elements resolved
-- CHECK-NEXT: sources of s: item 8, item 9, item 10, item 11; elements resolved
-- CHECK-NEXT: sources of t: item 12, item 13, item 14, item 15; elements resolved
-- CHECK-NEXT: sources of o: item 16, item 17, item 18, item 19; elements resolved
-- CHECK-NEXT: sources of z: item 20; resolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a : in std_logic_vector(3 downto 0); b, c : in std_logic; q, r, s, t, o : out std_logic_vector(3 downto 0);
        z : out std_logic);
end entity;
architecture rtl of top is
begin
  process (all) begin
    for k in 0 to 3 loop
      q(k) <= a((k - 3) mod 4);
      r(k) <= a((k - 3) rem 4 + 3);
    end loop;
  end process;
  -- Without the value on the left the index on the right would be outside the range.
  process (all) begin
    for k in 0 to 3 loop
      s(k) <= '0';
      if k > 0 and a(k - 1) = '1' then
        s(k) <= b;
      end if;
      t(k) <= '0';
      if k = 3 or a(k + 1) = '1' then
        t(k) <= b;
      end if;
    end loop;
  end process;
  process (all) begin
    for k in 3 downto 0 loop
      case k is
        when 1 to 2 => o(k) <= a(k);
        when 3 => o(k) <= b;
        when others => o(k) <= c;
      end case;
    end loop;
  end process;
  process (all) begin
    z <= '0';
    for k in 1 downto 0 loop
      if natural'(k - 1) = 0 then
        z <= a(k);
      end if;
    end loop;
  end process;
end architecture;
