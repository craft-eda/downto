-- A driver that gets the value of its own signal is a latch only if nothing forces or
-- releases the signal. While s1 to s3 are forced their drivers take the forced value, and
-- keep it after the release. The procedures stand outside of the processes, and the ones of
-- the package have a parameter of mode in. The signal s4 is not forced (WS-5, WS-6,
-- LRM 10.5.2.1, 10.5.2.2, 14.7.3.3).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign s1 : type 0, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (a = '1'): d, else s1
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: assign s2 : type 0, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (a = '1'): d, else s2
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: assign s3 : type 0, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (a = '1'): d, else s3
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 3
-- CHECK-NEXT: item 3: latch s4 : type 0, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (a = '1')
-- CHECK-NEXT: data: d
-- CHECK-NEXT: initial: 2, given
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (force) at t.vhd:{{[0-9.]+}}: a signal is forced or released (LRM 10.5.2.1)
-- CHECK-NEXT: without item: s1
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (force) at t.vhd:{{[0-9.]+}}: a signal is forced or released (LRM 10.5.2.1)
-- CHECK-NEXT: sources of s1: item 0, effective value forced; resolved
-- CHECK-NEXT: sources of s2: item 1, effective value forced; resolved
-- CHECK-NEXT: sources of s3: item 2, effective value forced; resolved
-- CHECK-NEXT: sources of s4: item 3; resolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0704]: the driver of s1 has no item: a signal is forced or released (LRM 10.5.2.1) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0704]: the process has no items: a signal is forced or released (LRM 10.5.2.1) (in work.top(rtl))
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
package util is
  procedure on_any(signal s : inout std_logic);
  procedure on_in(signal s : in std_logic; free : in boolean);
  procedure two(signal s : in std_logic; free : in boolean);
end package;
package body util is
  procedure on_any(signal s : inout std_logic) is begin s <= force out '1'; end procedure;
  procedure on_in(signal s : in std_logic; free : in boolean) is begin
    if free then s <= release; else s <= force '1'; end if;
  end procedure;
  procedure two(signal s : in std_logic; free : in boolean) is begin on_in(s, free); end procedure;
end package body;
library ieee;
use ieee.std_logic_1164.all;
use work.util.all;
entity top is port (a, b, d : in std_logic); end entity;
architecture rtl of top is
  signal s1, s2, s3, s4 : std_logic := '0';
  procedure set is begin s1 <= force '1'; two(s3, false); end procedure;
  procedure clear is begin s1 <= release; two(s3, true); end procedure;
begin
  process (all) begin if a = '1' then s1 <= d; else s1 <= s1; end if; end process;
  process (all) begin if a = '1' then s2 <= d; else s2 <= s2; end if; end process;
  process (all) begin if a = '1' then s3 <= d; else s3 <= s3; end if; end process;
  process (all) begin if a = '1' then s4 <= d; else s4 <= s4; end if; end process;
  process (b) begin
    if b = '1' then set; elsif b = '0' then clear; end if;
  end process;
  process (b) begin on_in(s2, b = '1'); end process;
end architecture;
