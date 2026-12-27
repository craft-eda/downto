-- A physical or floating-point value that is not static has no item: one that a
-- condition or selector chooses, too. A static one has (WS-3).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (type) at t.vhd:{{[0-9.]+}}: a physical or floating-point value is not static
-- CHECK-NEXT: without item: r
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (type) at t.vhd:{{[0-9.]+}}: a physical or floating-point value is not static
-- CHECK-NEXT: without item: t
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (type) at t.vhd:{{[0-9.]+}}: a physical or floating-point value is not static
-- CHECK-NEXT: without item: r2
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (type) at t.vhd:{{[0-9.]+}}: a physical or floating-point value is not static
-- CHECK-NEXT: without item: p
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (type) at t.vhd:{{[0-9.]+}}: a physical or floating-point value is not static
-- CHECK-NEXT: without item: v
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign r3 : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 1.0
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: assign r4 : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 1.0
-- CHECK-NEXT: not yet emitted: sources of signals (WS-10)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0706]: the driver of r has no item: a physical or floating-point value is not static (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0706]: the driver of t has no item: a physical or floating-point value is not static (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0706]: the driver of r2 has no item: a physical or floating-point value is not static (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0706]: the driver of p has no item: a physical or floating-point value is not static (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0706]: the driver of v has no item: a physical or floating-point value is not static (in work.top(rtl))
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  generic (n : integer := 2);
  port (b : in bit);
end entity;
architecture rtl of top is
  type pair is record r : real; b : bit; end record;
  type reals is array (0 to 1) of real;
  signal r, r2, r3, r4 : real;
  signal t : time;
  signal p : pair;
  signal v : reals;
begin
  r <= 1.0 when b = '1' else 2.0;
  t <= 1 ns when b = '1' else 2 ns;
  with b select r2 <= 1.0 when '0', 2.0 when '1';
  p <= (1.0, '0') when b = '1' else (2.0, '1');
  v <= (1.0, 2.0) when b = '1' else (2.0, 1.0);
  r3 <= 1.0 when n = 2 else 2.0;
  r4 <= 1.0;
end architecture;
