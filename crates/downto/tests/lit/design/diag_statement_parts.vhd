-- The cause of what a statement does not know lies in the declarations its
-- parts name (DS-12): the type of a selector for a choice, the type
-- declaration for a literal of it, the actual of a generic subprogram for a
-- call of it, and the subtype of a signal or variable for its index range.
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.leaf(rtl)
-- CHECK: unknown 0: what generic subprogram g denotes: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch2 is not declared
-- CHECK-NEXT: unknown 1: the value assigned: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch2 is not declared
-- CHECK-NEXT: generic g : subprogram is unknown 0 at
-- CHECK-NEXT: port a : in type 0, unresolved at
-- CHECK-NEXT: port q : out type 0, unresolved at
-- CHECK-NEXT: process in block 0: process on list a at
-- CHECK-NEXT: q <= unknown 1
-- CHECK: unit 1: work.top(rtl)
-- CHECK: unknown 0: the subtype of signal t: error, DT0386 at t.vhd:{{[0-9.]+}}: a bound of an integer type definition is only globally static, as period is a generic: it must be locally static (LRM 5.2.3.1, 9.4.2)
-- CHECK-NEXT: unknown 1: the subtype of signal s: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch1 is not declared
-- CHECK-NEXT: unknown 2: an index range of signal open_s: error, DT0311 at t.vhd:{{[0-9.]+}}: a signal must have a fully constrained subtype, and bit_vector is not fully constrained here
-- CHECK-NEXT: unknown 3: an index range of variable open_v: error, DT0311 at t.vhd:{{[0-9.]+}}: a variable must have a fully constrained subtype, and bit_vector is not fully constrained here
-- CHECK-NEXT: unknown 4: the value assigned: error, DT0386 at t.vhd:{{[0-9.]+}}: a bound of an integer type definition is only globally static, as period is a generic: it must be locally static (LRM 5.2.3.1, 9.4.2)
-- CHECK-NEXT: unknown 5: what a choice of the case statement stands for: error, DT0206 at t.vhd:{{[0-9.]+}}: idle is not declared
-- CHECK-NEXT: generic period : type 0 = 4 at
-- CHECK-NEXT: port clk : in type 1, unresolved at
-- CHECK-NEXT: port q : out type 1, unresolved at
-- CHECK-NEXT: signal t : unknown 0, unresolved at
-- CHECK-NEXT: signal s : unknown 1, resolution unknown 1 at
-- CHECK-NEXT: signal open_s : type 3, unresolved at
-- CHECK-NEXT: instance u in block 0: unit 0 at
-- CHECK-NEXT: port 0 => clk
-- CHECK-NEXT: port 1 => q
-- CHECK-NEXT: process p in block 0: process on list clk at
-- CHECK-NEXT: variable open_v : type 4 at
-- CHECK-NEXT: variable k : type 0 at
-- CHECK-NEXT: t <= unknown 4
-- CHECK-NEXT: unknown 5
-- CHECK-NEXT: k := open_s'length : type 5
-- CHECK-NEXT: open_v := open_s
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0386]: a bound of an integer type definition is only globally static, as period is a generic: it must be locally static (LRM 5.2.3.1, 9.4.2)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0206]: nosuch1 is not declared
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0311]: a signal must have a fully constrained subtype, and bit_vector is not fully constrained here
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0206]: nosuch2 is not declared
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0311]: a variable must have a fully constrained subtype, and bit_vector is not fully constrained here
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0206]: idle is not declared
-- FILE: t.vhd
entity leaf is
  generic (function g(x : bit) return bit);
  port (a : in bit; q : out bit);
end entity;
architecture rtl of leaf is
begin
  process (a)
  begin
    q <= g(a);
  end process;
end architecture;
entity top is
  generic (period : integer := 4);
  port (clk : in bit; q : out bit);
end entity;
architecture rtl of top is
  type ticks is range 0 to period;
  signal t : ticks;
  signal s : nosuch1;
  signal open_s : bit_vector;
begin
  u : entity work.leaf generic map (g => nosuch2) port map (a => clk, q => q);
  p : process (clk)
    variable open_v : bit_vector;
    variable k : integer;
  begin
    t <= 0;
    case s is
      when idle => k := 1;
      when others => k := 2;
    end case;
    k := open_s'length;
    open_v := open_s;
  end process;
end architecture;
