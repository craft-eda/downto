-- What later versions of the stage lower in a process is refused with `unknown`:
-- a subprogram that drives a signal and is not called, drivers that are 'Z' in part,
-- and some forms of targets and variables (WS-5, WS-7 to WS-10, WS-12). A process with
-- an edge, a loop, a case statement, a call or a wait statement at its end is lowered.
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: state 0: variable n of process 12 : type 7 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: register s(0) : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': a
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1, 2, 3, 4
-- CHECK-NEXT: item 1: latch s(0 to 0) : type 15, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: false
-- CHECK-NEXT: data: hold
-- CHECK-NEXT: initial: (0) (0 to 0), default
-- CHECK-NEXT: item 2: assign s(1) : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: item 3: assign s(2) : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: item 4: latch s(3 to 12) : type 16, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: false
-- CHECK-NEXT: data: hold
-- CHECK-NEXT: initial: (0, 0, 0, 0, 0, 0, 0, 0, 0, 0) (3 to 12), default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 5
-- CHECK-NEXT: item 5: assign s(3) : type 3, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: case i, 0: a, others: b
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 6
-- CHECK-NEXT: item 6: assign s(4) : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: case i, 0: a, others: b
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 7
-- CHECK-NEXT: item 7: assign s(5) : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 8
-- CHECK-NEXT: item 8: assign s(6) : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: ieee.std_logic_1164."not"[ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](a)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 9
-- CHECK-NEXT: item 9: assign s(7) : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a driver that is 'Z' in part is not lowered by this version of the stage
-- CHECK-NEXT: without item: s(8)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a driver that is 'Z' in part is not lowered by this version of the stage
-- CHECK-NEXT: without item: s(9)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a process that declares a subprogram with an assignment to a signal or a call of a procedure and does not call it is not lowered by this version of the stage
-- CHECK-NEXT: without item: s(11)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a target of this form is not lowered by this version of the stage
-- CHECK-NEXT: without item: t
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: an index of an alias that is not static is not lowered by this version of the stage
-- CHECK-NEXT: without item: u
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 10, 11
-- CHECK-NEXT: item 10: latch state 0 : type 7, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: true
-- CHECK-NEXT: data: hold with (0, 0) => a with (0, 1) => a with (1, 0) => b with (1, 1) => b
-- CHECK-NEXT: initial: (0, 0, 0, 0) (0 to 1) (0 to 1), default
-- CHECK-NEXT: item 11: assign m : type 7, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: state 0 with (0, 0) => a with (0, 1) => a with (1, 0) => b with (1, 1) => b
-- CHECK-NEXT: sources of a: unknown; resolved
-- CHECK-NEXT: sources of b: unknown; resolved
-- CHECK-NEXT: sources of c: unknown; resolved
-- CHECK-NEXT: sources of i: unknown; unresolved
-- CHECK-NEXT: sources of v: unknown; elements resolved
-- CHECK-NEXT: sources of s: item 0, item 1, item 2, item 3, item 4, item 5, item 6, item 7, item 8, item 9, process 7, process 8, process 9, unknown; elements resolved
-- CHECK-NEXT: sources of t: process 10, unknown; elements resolved
-- CHECK-NEXT: sources of u: process 11, unknown; elements resolved
-- CHECK-NEXT: sources of m: item 11, unknown; elements resolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of s(8) has no item: a driver that is 'Z' in part is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of s(9) has no item: a driver that is 'Z' in part is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of s(11) has no item: a process that declares a subprogram with an assignment to a signal or a call of a procedure and does not call it is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of t has no item: a target of this form is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of u has no item: an index of an alias that is not static is not lowered by this version of the stage (in work.top(rtl))
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a, b, c : in std_logic; i : in integer range 0 to 3; v : in std_logic_vector(3 downto 0));
end entity;
architecture rtl of top is
  type matrix is array (0 to 1, 0 to 1) of std_logic;
  signal s : std_logic_vector(0 to 12);
  signal t, u : std_logic_vector(3 downto 0);
  signal m : matrix;
  function f(x : std_logic) return std_logic is
  begin
    return not x;
  end function;
  procedure p(signal x : in std_logic; signal y : out std_logic) is
  begin
    y <= x;
  end procedure;
begin
  process (all) begin if rising_edge(c) then s(0) <= a; end if; end process;
  process (all) begin for k in 1 to 2 loop s(k) <= a; end loop; end process;
  process (all) begin
    case i is
      when 0 => s(3) <= a;
      when others => s(3) <= b;
    end case;
  end process;
  process (all) begin with i select s(4) <= a when 0, b when others; end process;
  process (all) begin p(a, s(5)); end process;
  process (all) begin s(6) <= f(a); end process;
  process begin s(7) <= a; wait on a; end process;
  process (all) begin s(8) <= 'Z'; if a = '1' then s(8) <= b; end if; end process;
  process (all)
    variable n : std_logic;
  begin
    n := 'Z';
    if a = '1' then n := b; end if;
    s(9) <= n;
  end process;
  -- The procedure is not called, but its assignment gives the process a driver.
  process (all)
    procedure q is begin s(10) <= a; end procedure;
  begin
    s(11) <= a;
  end process;
  process (all) begin t <= v; t(i downto 0) <= v(i downto 0); end process;
  process (all)
    variable n : std_logic_vector(3 downto 0);
    alias k : std_logic_vector(0 to 3) is n;
  begin
    n := v;
    k(i) := a;
    u <= n;
  end process;
  process (all)
    variable n : matrix;
  begin
    n(0, 0) := a;
    n(0, 1) := a;
    n(1, 0) := b;
    n(1, 1) := b;
    m <= n;
  end process;
end architecture;
