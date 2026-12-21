-- Where the language requires a static expression typing checks it: the
-- bounds of integer, floating and physical type definitions and the choices
-- of case statements and of selected signal, variable and force assignments
-- are locally static (LRM 5.2.3.1, 5.2.4.1, 5.2.5.1, 9.4.2, 10.5.4, 10.6.4,
-- 10.9); the time of a disconnection specification, the range of a for
-- generate, the condition of an if generate and the expression and choices
-- of a case generate are globally static (LRM 7.4, 9.4.3, 11.8).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:160..161: error[DT0386]: a bound of an integer type definition is only globally static, as g is a generic: it must be locally static (LRM 5.2.3.1, 9.4.2)
-- CHECK-NEXT: t.vhd:197..204: error[DT0386]: a bound of a floating type definition is only globally static, as g is a generic: it must be locally static (LRM 5.2.5.1, 9.4.2)
-- CHECK-NEXT: t.vhd:232..233: error[DT0386]: a bound of a physical type definition is only globally static, as g is a generic: it must be locally static (LRM 5.2.4.1, 9.4.2)
-- CHECK-NEXT: t.vhd:427..428: error[DT0386]: the time of a disconnection specification is not static, as d is a signal: it must be static (LRM 7.4, 9.4)
-- CHECK-NEXT: t.vhd:454..460: error[DT0386]: the discrete range of a for generate statement is not static, as p is a port: it must be static (LRM 11.8, 9.4)
-- CHECK-NEXT: t.vhd:499..508: error[DT0386]: the condition of an if generate statement is not static, as clk is a port: it must be static (LRM 11.8, 9.4)
-- CHECK-NEXT: t.vhd:548..549: error[DT0386]: the expression of a case generate statement is not static, as p is a port: it must be static (LRM 11.8, 9.4.3)
-- CHECK-NEXT: t.vhd:640..641: error[DT0386]: this choice is only globally static, as g is a generic: it must be locally static (LRM 9.4.2, 10.5.4, 10.9)
-- CHECK-NEXT: t.vhd:702..703: error[DT0386]: this choice is not static, as s is a signal: it must be static (LRM 11.8, 9.4.3)
-- CHECK-NEXT: t.vhd:811..812: error[DT0386]: this choice is only globally static, as g is a generic: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:833..834: error[DT0386]: this choice is not static, as p is a port: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:921..922: error[DT0386]: this choice is only globally static, as g is a generic: it must be locally static (LRM 9.4.2, 10.6.4, 10.9)
-- CHECK-NEXT: t.vhd:986..987: error[DT0386]: this choice is only globally static, as g is a generic: it must be locally static (LRM 9.4.2, 10.5.4, 10.9)
-- CHECK-NEXT: t.vhd:1057..1058: error[DT0386]: this choice is only globally static, as g is a generic: it must be locally static (LRM 9.4.2, 10.5.4, 10.9)
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
  generic (g : integer := 3; fast : boolean := true);
  port (p : in integer; clk : in bit);
end;
architecture a of e is
  type small is range 0 to g;
  type real_range is range 0.0 to real(g);
  type dist is range 0 to g
    units
      um;
      mm = 1000 um;
    end units;
  signal s : integer;
  signal d : time;
  signal b : bit_vector(0 to 3);
  signal gs : integer register;
  disconnect gs : integer after d;
begin
  rows : for i in 0 to p generate
  end generate;
  maybe : if clk = '1' generate
  end generate;
  pick : case p generate
    when 0 =>
    when others =>
  end generate;
  with p select
    s <= 1 when g,
         2 when others;
  pick2 : case g generate
    when s =>
    when others =>
  end generate;
  process
    variable v : integer;
  begin
    case v is
      when g => null;
      when p => null;
      when others => null;
    end case;
    with v select
      v := 1 when g,
           2 when others;
    with v select
      s <= 1 when g,
           2 when others;
    with v select
      s <= force 1 when g,
                 2 when others;
    wait;
  end process;
end;
