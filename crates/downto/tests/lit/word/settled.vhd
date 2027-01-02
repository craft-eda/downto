-- A process without an edge that reads a variable before it assigns it has the
-- items of the process after as many runs for the same signals as it takes until
-- nothing changes. They are marked, and there is a warning for each variable, at
-- its first read (WS-2, WS-5, WS-12, LRM 6.4.2.4, RTL 6.4 b).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
-- CHECK-NEXT: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process one in block 0 at t.vhd:{{[0-9.]+}}: items 0, 1
-- CHECK-NEXT: read before assigned: v at t.vhd:380..381, assigned at t.vhd:387..400
-- CHECK-NEXT: item 0: assign q0 : type 0, start run, settled, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: ieee.std_logic_1164."and"[ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](a, b)
-- CHECK-NEXT: item 1: assign r0 : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- Three runs.
-- CHECK-NEXT: process chain in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: read before assigned: a1 at t.vhd:{{[0-9.]+}}, assigned at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: read before assigned: a2 at t.vhd:{{[0-9.]+}}, assigned at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: item 2: assign q1 : type 0, start run, settled, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: process branch in block 0 at t.vhd:{{[0-9.]+}}: items 3, 4
-- CHECK-NEXT: read before assigned: v at t.vhd:{{[0-9.]+}}, assigned at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: item 3: assign q2 : type 0, start run, settled, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (s = '1'): a, else b
-- A read behind an assignment on one path alone.
-- CHECK-NEXT: item 4: assign r2 : type 0, start run, settled, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (b = '1'): b, else a
-- CHECK-NEXT: process parts in block 0 at t.vhd:{{[0-9.]+}}: items 5, 6, 7
-- CHECK-NEXT: read before assigned: r at t.vhd:{{[0-9.]+}}, assigned at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: read before assigned: w at t.vhd:{{[0-9.]+}}, assigned at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: item 5: assign y(3) : type {{[0-9]+}}, start run, settled, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: b
-- CHECK-NEXT: item 6: assign y(2 downto 1) : type {{[0-9]+}}, start run, settled, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: x(3 downto 2) as type {{[0-9]+}}
-- CHECK-NEXT: item 7: assign y(0) : type {{[0-9]+}}, start run, settled, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: x(0)
-- CHECK: t.vhd:380..381: warning[DT0922]: variable v is read before the process assigns it, so it has the value of the run before; the items have the value of the process after further runs for the same signals (LRM 6.4.2.4) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:387..400: note: it is assigned here
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0922]: variable a1 is read before the process assigns it, so it has the value of the run before; the items have the value of the process after further runs for the same signals (LRM 6.4.2.4) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: note: it is assigned here
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0922]: variable a2 is read before the process assigns it, so it has the value of the run before; the items have the value of the process after further runs for the same signals (LRM 6.4.2.4) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: note: it is assigned here
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0922]: variable v is read before the process assigns it, so it has the value of the run before; the items have the value of the process after further runs for the same signals (LRM 6.4.2.4) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: note: it is assigned here
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0922]: variable r is read before the process assigns it, so it has the value of the run before; the items have the value of the process after further runs for the same signals (LRM 6.4.2.4) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: note: it is assigned here
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0922]: variable w is read before the process assigns it, so it has the value of the run before; the items have the value of the process after further runs for the same signals (LRM 6.4.2.4) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: note: it is assigned here
-- CHECK-NOT: warning
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a, b, s : in std_logic; x : in std_logic_vector(3 downto 0);
        q0, r0, q1, q2, r2 : out std_logic; y : out std_logic_vector(3 downto 0));
end entity;
architecture rtl of top is
  type pair is record
    f, g : std_logic;
  end record;
begin
  one : process (all)
    variable v : std_logic;
  begin
    q0 <= v;
    v := a and b;
    r0 <= a;
  end process;
  chain : process (all)
    variable a1, a2 : std_logic;
  begin
    q1 <= a1;
    a1 := a2;
    a2 := a;
  end process;
  branch : process (all)
    variable v : std_logic;
  begin
    if s = '1' then
      q2 <= v;
    else
      q2 <= b;
    end if;
    if b = '1' then
      v := b;
    end if;
    r2 <= v;
    v := a;
  end process;
  parts : process (all)
    variable r : pair;
    variable w : std_logic_vector(3 downto 0);
  begin
    y(3) <= r.g;
    y(2 downto 1) <= w(3 downto 2);
    y(0) <= w(0);
    w := x;
    r.f := a;
    r.g := b;
  end process;
end architecture;
