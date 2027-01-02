-- An enable is a `select` in the data, with `hold` where the edge leaves the
-- value alone. A read of the signal itself is no `hold` (WS-4, WS-7, RTL
-- 6.1.3.1).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: register q : type 0, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: async (r = '1'): '0'
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': select (en = '1'): d, else hold
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: register qe : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': select (en = '1'): d, else hold
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: register qi : type 0, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': select (en = '1'): a, (e2 = '1'): d, else hold
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 3
-- CHECK-NEXT: item 3: register qv : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': select (en = '1'): ieee.std_logic_1164."and"[ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](a, d), else hold
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 4
-- CHECK-NEXT: item 4: register qs : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': select (en = '1'): a, (e2 = '1'): d, else hold
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 5
-- CHECK-NEXT: item 5: register qt : type 0, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': select (r = '1'): '0', (en = '1'): d, else hold
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 6
-- CHECK-NEXT: item 6: register qo : type 0, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': select (en = '1'): d, else qo
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: sources of q: item 0; resolved
-- CHECK-NEXT: sources of qe: item 1; resolved
-- CHECK-NEXT: sources of qi: item 2; resolved
-- CHECK-NEXT: sources of qv: item 3; resolved
-- CHECK-NEXT: sources of qs: item 4; resolved
-- CHECK-NEXT: sources of qt: item 5; resolved
-- CHECK-NEXT: sources of qo: item 6; resolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (c, r, en, e2, a, d : in std_logic; q, qe, qi, qv, qs, qt : out std_logic; qo : buffer std_logic);
end entity;
architecture rtl of top is
begin
  process (c, r) begin
    if r = '1' then q <= '0'; elsif rising_edge(c) then if en = '1' then q <= d; end if; end if;
  end process;
  -- In the condition of the edge, from either side.
  process (c) begin if en = '1' and rising_edge(c) then qe <= d; end if; end process;
  process (c) begin
    if en = '1' and rising_edge(c) then qi <= a; elsif e2 = '1' and rising_edge(c) then qi <= d; end if;
  end process;
  -- By way of a variable, by a conditional assignment, and a synchronous reset.
  process (c)
    variable n : std_logic;
  begin
    if rising_edge(c) then n := a and d; if en = '1' then qv <= n; end if; end if;
  end process;
  process (c) begin if rising_edge(c) then qs <= a when en = '1' else d when e2 = '1'; end if; end process;
  process (c) begin
    if rising_edge(c) then
      if r = '1' then qt <= '0'; elsif en = '1' then qt <= d; end if;
    end if;
  end process;
  process (c) begin if rising_edge(c) then if en = '1' then qo <= d; else qo <= qo; end if; end if; end process;
end architecture;
