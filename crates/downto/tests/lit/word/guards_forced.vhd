-- A signal that a statement of the unit forces or releases does not have the value of its
-- driver alone. After a release of its driving value while the driver is off, one of kind
-- register keeps the value it was forced to, which the driver need not have had, so its driver is a
-- three-state driver and not a latch. That is the item for each signal that is forced, also
-- where only its effective value is. It counts for a force in a procedure outside of the
-- processes, at any depth, by an alias, and through a signal parameter, one of mode in and
-- one of a function too. The signals k5 and kv(0) are not forced (WS-5, WS-6, WS-10,
-- LRM 10.5.2.1, 10.5.2.2, 14.7.3.2, 14.7.3.3).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (force) at t.vhd:{{[0-9.]+}}: a signal is forced or released (LRM 10.5.2.1)
-- CHECK-NEXT: without item: k0, k6
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (force) at t.vhd:{{[0-9.]+}}: a signal is forced or released (LRM 10.5.2.1)
-- CHECK-NEXT: without item: k1, kv(2)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (force) at t.vhd:{{[0-9.]+}}: a signal is forced or released (LRM 10.5.2.1)
-- CHECK-NEXT: without item: k2
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (force) at t.vhd:{{[0-9.]+}}: a signal is forced or released (LRM 10.5.2.1)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (force) at t.vhd:{{[0-9.]+}}: a signal is forced or released (LRM 10.5.2.1)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (force) at t.vhd:{{[0-9.]+}}: a signal is forced or released (LRM 10.5.2.1)
-- CHECK-NEXT: without item: q
-- CHECK-NEXT: process in block 1 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: tristate k0 : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: d
-- CHECK-NEXT: off: null
-- CHECK-NEXT: process in block 1 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: tristate k1 : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: d
-- CHECK-NEXT: off: null
-- CHECK-NEXT: process in block 1 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: tristate k2 : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: d
-- CHECK-NEXT: off: null
-- CHECK-NEXT: process in block 1 at t.vhd:{{[0-9.]+}}: items 3
-- CHECK-NEXT: item 3: tristate k3 : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: d
-- CHECK-NEXT: off: null
-- CHECK-NEXT: process in block 1 at t.vhd:{{[0-9.]+}}: items 4
-- CHECK-NEXT: item 4: tristate k4 : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: d
-- CHECK-NEXT: off: null
-- CHECK-NEXT: process in block 1 at t.vhd:{{[0-9.]+}}: items 5
-- CHECK-NEXT: item 5: latch k5 : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: d
-- CHECK-NEXT: initial: 2, given
-- CHECK-NEXT: process in block 1 at t.vhd:{{[0-9.]+}}: items 6
-- CHECK-NEXT: item 6: tristate k6 : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: d
-- CHECK-NEXT: off: null
-- CHECK-NEXT: process in block 1 at t.vhd:{{[0-9.]+}}: items 7
-- CHECK-NEXT: item 7: tristate k7 : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: d
-- CHECK-NEXT: off: null
-- CHECK-NEXT: process in block 1 at t.vhd:{{[0-9.]+}}: items 8
-- CHECK-NEXT: item 8: latch kv(0) : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 1 at t.vhd:{{[0-9.]+}}: items 9
-- CHECK-NEXT: item 9: tristate kv(2) : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: d
-- CHECK-NEXT: off: null
-- CHECK-NEXT: sources of q: process 5; unresolved
-- CHECK-NEXT: sources of k0: item 0, driving value forced; resolved
-- CHECK-NEXT: sources of k1: item 1, driving value forced; resolved
-- CHECK-NEXT: sources of k2: item 2, process 2, driving value forced; resolved
-- CHECK-NEXT: sources of k3: item 3, effective value forced; resolved
-- CHECK-NEXT: sources of k4: item 4, effective value forced; resolved
-- CHECK-NEXT: sources of k5: item 5; resolved
-- CHECK-NEXT: sources of k6: item 6, driving value forced; resolved
-- CHECK-NEXT: sources of k7: item 7, effective value forced; resolved
-- CHECK-NEXT: sources of kv: item 8, item 9, driving value forced; elements resolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0704]: the driver of k2 has no item: a signal is forced or released (LRM 10.5.2.1) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0704]: the process has no items: a signal is forced or released (LRM 10.5.2.1) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0704]: the drivers of k0 and other signals have no items: a signal is forced or released (LRM 10.5.2.1) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0704]: the drivers of k1 and other signals have no items: a signal is forced or released (LRM 10.5.2.1) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0704]: the driver of q has no item: a signal is forced or released (LRM 10.5.2.1) (in work.top(rtl))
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
entity top is port (en, a, d : in std_logic; q : out boolean); end entity;
architecture rtl of top is
  signal k0, k1, k2, k3, k4, k5, k6, k7 : std_logic register := '0';
  signal kv : std_logic_vector(0 to 3) register;
  alias ka is k6;
  procedure set is begin k0 <= force out '1'; ka <= force out '1'; end procedure;
  procedure clear is begin k0 <= release out; ka <= release out; end procedure;
  procedure deep is
    procedure below is begin k1 <= force out '1'; kv(2) <= force out '1'; end procedure;
  begin
    below;
  end procedure;
  impure function f(signal s : in std_logic; free : in boolean) return boolean is
  begin
    if free then s <= release; else s <= force '1'; end if;
    return free;
  end function;
begin
  g : block (en = '1') is begin
    k0 <= guarded d;
    k1 <= guarded d;
    k2 <= guarded d;
    k3 <= guarded d;
    k4 <= guarded d;
    k5 <= guarded d;
    k6 <= guarded d;
    k7 <= guarded d;
    kv(0) <= guarded d;
    kv(2) <= guarded d;
  end block;
  process (a) begin
    if a = '1' then set; elsif a = '0' then clear; end if;
  end process;
  process (a) begin deep; end process;
  process (a) begin on_any(k2); end process;
  process (a) begin on_in(k3, a = '1'); end process;
  two(k4, a = '1');
  q <= f(k7, a = '1');
end architecture;
