-- An assertion or report assigns no signal: it has no item, and the process
-- lists its place. So does a concurrent assertion, and one of the entity (WS-4,
-- WS-5, LRM 10.3, 10.4, 11.5, RTL 8.8.2, 8.8.3, 8.9.4).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: no items
-- CHECK-NEXT: left out: assertion at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: process checks in block 0 at t.vhd:{{[0-9.]+}}: no items
-- CHECK-NEXT: left out: assertion at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign y : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: ieee.std_logic_1164."and"[ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](a, b)
-- CHECK-NEXT: left out: assertion at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: left out: assertion at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a process without a sensitivity list is not lowered by this version of the stage
-- CHECK-NEXT: not yet emitted: sources of signals (WS-10)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the process has no items: a process without a sensitivity list is not lowered by this version of the stage (in work.top(rtl))
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a, b : in std_logic; y : out std_logic);
begin
  assert a /= 'X' report "a is unknown" severity warning;
end entity;
architecture rtl of top is
begin
  checks : assert a = b report "a and b differ" severity error;
  process (all)
    variable n : std_logic;
  begin
    n := a and b;
    assert n = '1';
    if b = '1' then
      report "b is " & std_logic'image(b);
    end if;
    y <= n;
  end process;
  process begin
    assert false;
    wait;
  end process;
end architecture;
