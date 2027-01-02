-- A process without an edge that reads a variable before it assigns it has no
-- items where it does not settle: where the variable keeps or changes its value
-- with each run, where a driver keeps what it got, or where the process runs once
-- or changes the signals of its next run itself. Nor has it where a further run
-- could have an error that the first one does not have, in what the variable
-- decides about or in a value that the settled one does not show, where the driver
-- has a pulse rejection limit, or where it has an edge (WS-5, WS-12, LRM 6.4.2.4,
-- 10.5.2.2, 10.6.2.1, RTL 6.4 b).
-- RUN: downto word --top work.top t.vhd | FileCheck %s
-- CHECK: downto-word 2
-- CHECK-NEXT: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process toggle in block 0 at t.vhd:{{[0-9.]+}}: refused (unsettled) at t.vhd:{{[0-9.]+}}: q(0) can change in a second run for the same signals, as it depends on v from the run before (LRM 6.4.2.4)
-- CHECK: process swap in block 0 at t.vhd:{{[0-9.]+}}: refused (unsettled) at t.vhd:{{[0-9.]+}}: q(1) can change in a second run for the same signals, as it depends on v from the run before (LRM 6.4.2.4)
-- CHECK: process kept in block 0 at t.vhd:{{[0-9.]+}}: refused (unsettled) at t.vhd:{{[0-9.]+}}: q(2) can change in a second run for the same signals, as it depends on v from the run before (LRM 6.4.2.4)
-- CHECK: process latched in block 0 at t.vhd:{{[0-9.]+}}: refused (unsettled) at t.vhd:{{[0-9.]+}}: q(3) can change in a second run for the same signals, as it depends on v from the run before (LRM 6.4.2.4)
-- CHECK: process once in block 0 at t.vhd:{{[0-9.]+}}: refused (unsettled) at t.vhd:{{[0-9.]+}}: q(4) can change in a second run for the same signals, as it depends on v from the run before (LRM 6.4.2.4)
-- CHECK: process constants in block 0 at t.vhd:{{[0-9.]+}}: refused (unsettled) at t.vhd:{{[0-9.]+}}: q(5) can change in a second run for the same signals, as it depends on v from the run before (LRM 6.4.2.4)
-- CHECK: process own in block 0 at t.vhd:{{[0-9.]+}}: refused (unsettled) at t.vhd:{{[0-9.]+}}: q(6) depends on a variable from the run before, and after another run on n, which the process drives itself (LRM 6.4.2.4)
-- CHECK: process index in block 0 at t.vhd:{{[0-9.]+}}: refused (unsettled) at t.vhd:{{[0-9.]+}}: a variable has its value from the run before here, and with the one after another run for the same signals an operation can be an error that the process does not have (LRM 6.4.2.4)
-- CHECK: process divisor in block 0 at t.vhd:{{[0-9.]+}}: refused (unsettled) at t.vhd:{{[0-9.]+}}: a variable has its value from the run before here
-- CHECK: process narrow in block 0 at t.vhd:{{[0-9.]+}}: refused (unsettled) at t.vhd:{{[0-9.]+}}: a variable has its value from the run before here
-- CHECK: process right_side in block 0 at t.vhd:{{[0-9.]+}}: refused (unsettled) at t.vhd:{{[0-9.]+}}: a variable has its value from the run before here
-- CHECK: process edge in block 0 at t.vhd:{{[0-9.]+}}: refused (unsettled) at t.vhd:{{[0-9.]+}}: q(11) can change in a second run for the same signals, as it depends on v from the run before (LRM 6.4.2.4)
-- CHECK: process list in block 0 at t.vhd:{{[0-9.]+}}: refused (sensitivity) at t.vhd:{{[0-9.]+}}: the process does not wait for a
-- CHECK: process chosen in block 0 at t.vhd:{{[0-9.]+}}: refused (unsettled) at t.vhd:{{[0-9.]+}}: a variable has its value from the run before here
-- CHECK: process dropped in block 0 at t.vhd:{{[0-9.]+}}: refused (unsettled) at t.vhd:{{[0-9.]+}}: a variable has its value from the run before here
-- CHECK: process rejecting in block 0 at t.vhd:{{[0-9.]+}}: refused (delay) at t.vhd:{{[0-9.]+}}: q(13) has a pulse rejection limit and depends on a variable from the run before, so that the value of one run can remove another that is still to come, and further runs for the same signals do not bring it back (LRM 10.5.2.2)
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a, b, c, en : in std_logic; m : in std_logic_vector(0 to 3); i : in integer range 0 to 7;
        q : out std_logic_vector(0 to 13); n : buffer std_logic; k, l : out integer range 0 to 3;
        o : out boolean; r : out std_logic; g : out integer range 0 to 7; h : out integer);
end entity;
architecture rtl of top is
begin
  toggle : process (all) variable v : std_logic := '0'; begin
    q(0) <= v;
    v := v xor a;
  end process;
  swap : process (all) variable v, w, x : std_logic; begin
    q(1) <= v and a;
    x := v; v := w; w := x;
  end process;
  kept : process (all) variable v : std_logic; begin
    q(2) <= '0';
    if en = '1' then q(2) <= v; v := a; end if;
  end process;
  -- The driver can keep what it got from the variable for more than one event.
  latched : process (all) variable v : std_logic; begin
    if en = '1' then q(3) <= v; end if;
    v := a;
  end process;
  once : process variable v : std_logic; begin
    q(4) <= v;
    v := a;
    wait;
  end process;
  constants : process (all) variable v : std_logic; begin
    q(5) <= v;
    v := '1';
  end process;
  own : process (all) variable v : std_logic; begin
    q(6) <= v;
    n <= a and b;
    v := n;
  end process;
  index : process (all) variable v : integer range 0 to 7 := 0; begin
    if v < 4 then q(7) <= m(v); else q(7) <= a; end if;
    v := i;
  end process;
  divisor : process (all) variable v : integer range 0 to 7 := 1; begin
    k <= i / v mod 4;
    v := i;
  end process;
  narrow : process (all) variable v : integer range 0 to 7 := 0; begin
    l <= v;
    v := i;
  end process;
  -- The right operand is evaluated where the left one is TRUE.
  right_side : process (all) variable v : boolean; begin
    o <= v and 1 / i = 1;
    v := a = '1';
  end process;
  edge : process (all) variable v : std_logic; begin
    if rising_edge(c) then r <= a; end if;
    q(11) <= v;
    v := b;
  end process;
  list : process (b) variable v : std_logic; begin
    q(12) <= v and b;
    v := a;
  end process;
  -- The variable decides about a value that can be below the range of the target.
  chosen : process (all) variable v : std_logic; begin
    if v = '1' then g <= i - 1; else g <= 0; end if;
    v := b;
  end process;
  -- The settled value of h could be 14, which no run gives it.
  dropped : process (all) variable v, w : integer range 0 to 7; begin
    w := v + i;
    h <= w;
    v := i;
  end process;
  rejecting : process (all) variable v : std_logic; begin
    q(13) <= v xor b after 2 ns;
    v := a;
  end process;
end architecture;
