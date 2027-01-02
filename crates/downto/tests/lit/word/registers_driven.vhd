-- A clock branch is marked where an item drives its clock, in the unit, by way of
-- ports, or in a package. A clock that a refused process drives, or none, has no
-- mark (WS-7, LRM 14.7.3.1, 14.7.3.4).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.gate(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign g : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: ieee.std_logic_1164."and"[ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](c, en)
-- CHECK-NEXT: sources of g: item 0; resolved
-- CHECK: unit 1: work.leaf(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: register q : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H' driven by an item: d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: sources of q: item 0; resolved
-- CHECK: unit 2: work.top(rtl)
-- CHECK: global 0 work.p.pulse : type 1, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: instance g in block 0: unit 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => c
-- CHECK-NEXT: port 1 => en
-- CHECK-NEXT: port 2 => pc
-- CHECK-NEXT: instance l in block 0: unit 1 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => gc
-- CHECK-NEXT: port 1 => d
-- CHECK-NEXT: port 2 => q(3)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign gc : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: ieee.std_logic_1164."and"[ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](c, en)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: register q(0) : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising gc from '0' 'L' to '1' 'H' driven by an item: d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: register half : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': ieee.std_logic_1164."not"[ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](half)
-- CHECK-NEXT: initial: 2, given
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 3
-- CHECK-NEXT: item 3: register q(1) : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising half from '0' 'L' to '1' 'H' driven by an item: d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 4
-- CHECK-NEXT: item 4: register q(2) : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising pc from '0' 'L' to '1' 'H' driven by an item: d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 5
-- CHECK-NEXT: item 5: assign work.p.pulse : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: b
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 6
-- CHECK-NEXT: item 6: register q(4) : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising global 0 from '0' to '1' driven by an item: d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 7
-- CHECK-NEXT: item 7: assign v(0) : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: c
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 8
-- CHECK-NEXT: item 8: register q(5) : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising v(1) from '0' 'L' to '1' 'H' driven by an item: d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 9
-- CHECK-NEXT: item 9: latch late : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: c
-- CHECK-NEXT: initial: 2, given
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 10
-- CHECK-NEXT: item 10: register q(6) : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising late from '0' 'L' to '1' 'H' driven by an item: d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (wait) at t.vhd:{{[0-9.]+}}: the process waits in more than one place
-- CHECK-NEXT: without item: none
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 11
-- CHECK-NEXT: item 11: register q(7) : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising none from '0' 'L' to '1' 'H': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: sources of q: item 1, item 3, item 4, item 6, item 8, item 10, item 11, instance 1 connection 2; elements resolved
-- CHECK-NEXT: sources of gc: item 0; resolved
-- CHECK-NEXT: sources of pc: instance 0 connection 2; resolved
-- CHECK-NEXT: sources of half: item 2; resolved
-- CHECK-NEXT: sources of late: item 9; resolved
-- CHECK-NEXT: sources of none: process 11; resolved
-- CHECK-NEXT: sources of v: item 7; elements resolved
-- CHECK-NEXT: sources of work.p.pulse: item 5; unresolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0707]: the driver of none has no item: the process waits in more than one place (in work.top(rtl))
-- FILE: t.vhd
package p is
  signal pulse : bit;
end package;
library ieee;
use ieee.std_logic_1164.all;
entity leaf is
  port (c, d : in std_logic; q : out std_logic);
end entity;
architecture rtl of leaf is
begin
  process (c) begin if rising_edge(c) then q <= d; end if; end process;
end architecture;
library ieee;
use ieee.std_logic_1164.all;
entity gate is
  port (c, en : in std_logic; g : out std_logic);
end entity;
architecture rtl of gate is
begin
  g <= c and en;
end architecture;
library ieee;
use ieee.std_logic_1164.all;
use work.p.all;
entity top is
  port (c, en, d : in std_logic; b : in bit; q : out std_logic_vector(0 to 7));
end entity;
architecture rtl of top is
  signal gc, pc, half, late, none : std_logic := '0';
  signal v : std_logic_vector(0 to 1);
begin
  gc <= c and en;
  process (gc) begin if rising_edge(gc) then q(0) <= d; end if; end process;
  -- A divided clock.
  process (c) begin if rising_edge(c) then half <= not half; end if; end process;
  process (half) begin if rising_edge(half) then q(1) <= d; end if; end process;
  -- Through a port, out of a unit and into another one.
  g : entity work.gate port map (c, en, pc);
  process (pc) begin if rising_edge(pc) then q(2) <= d; end if; end process;
  l : entity work.leaf port map (gc, d, q(3));
  pulse <= b;
  process (pulse) begin if rising_edge(pulse) then q(4) <= d; end if; end process;
  -- A part counts as the whole.
  v(0) <= c;
  process (v(1)) begin if rising_edge(v(1)) then q(5) <= d; end if; end process;
  -- A gated clock with a latch.
  process (c, en) begin if en = '1' then late <= c; end if; end process;
  process (late) begin if rising_edge(late) then q(6) <= d; end if; end process;
  -- No item drives this one.
  process begin wait on c; none <= c; wait on en; none <= '0'; end process;
  process (none) begin if rising_edge(none) then q(7) <= d; end if; end process;
end architecture;
