-- A concurrent assignment that has no other waveform than `unaffected` is a
-- null statement and gives no driver and no item. One with another waveform has
-- a driver, also where a static condition leaves it out: its initial value takes
-- part in the resolution, so its item is a latch that is never open (WS-4, WS-8,
-- LRM 10.5.2.1, 14.7.2).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: no items
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: latch z : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: false
-- CHECK-NEXT: data: hold
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: not yet emitted: sources of signals (WS-10)
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  generic (g : boolean := false);
  port (a : in std_logic; y, z : out std_logic);
end entity;
architecture rtl of top is
begin
  y <= unaffected;
  z <= a when g else unaffected;
end architecture;
