-- An instance of a package or subprogram is a declaration of its own, with the
-- declarations and statements of its uninstantiated one (LRM 4.4, 4.9). So a
-- subprogram of an instance is of the unit that declares the instance, and a
-- process with `all` of that unit can call one that reads a signal (11.3). It
-- cannot call one of an instance that is a library unit or that another unit
-- declares, nor a subprogram of a package that a subprogram of an instance
-- calls (DT0420). The processes `ok_*` have no error.
-- RUN: not downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: error[DT0420]: function one of package instance work.unit reads the signal gs,
-- CHECK-NEXT: note: the signal is read here
-- CHECK-NEXT: error[DT0420]: function plain of package work.lib reads the signal s, so a process of another design unit with the sensitivity list all cannot call it through function calls_lib (LRM 11.3)
-- CHECK-NEXT: note: the signal is read here
-- CHECK-NEXT: error[DT0420]: function two of package work.holder reads the signal gs,
-- CHECK-NEXT: note: the signal is read here
-- CHECK-NEXT: error[DT0420]: function nested of package work.holder reads the signal s, so a process of another design unit with the sensitivity list all cannot call it through function of_lib (LRM 11.3)
-- CHECK-NEXT: note: the signal is read here
-- CHECK-NEXT: error[DT0420]: function of_lib of package work.holder reads the signal s,
-- CHECK-NEXT: note: the signal is read here
-- CHECK-NEXT: error[DT0420]: function plain of package work.lib reads the signal s, so a process of another design unit with the sensitivity list all cannot call it through function own_calls_plain (LRM 11.3)
-- CHECK-NEXT: note: the signal is read here
-- CHECK-NEXT: error[DT0420]: function outside of package instance work.around reads the signal os, so a process of another design unit with the sensitivity list all cannot call it through function f (LRM 11.3)
-- CHECK-NEXT: note: the signal is read here
-- CHECK-NEXT: error[DT0420]: function f of package instance work.around reads the signal os,
-- CHECK-NEXT: note: the signal is read here
-- CHECK-NEXT: error[DT0420]: function outside of package instance work.around reads the signal os, so a process of another design unit with the sensitivity list all cannot call it through function f (LRM 11.3)
-- CHECK-NEXT: note: the signal is read here
-- CHECK-NEXT: error[DT0420]: function plain of package work.lib reads the signal s, so a process of another design unit with the sensitivity list all cannot call it through package pi (LRM 11.3)
-- CHECK-NEXT: note: the signal is read here
-- CHECK-NOT: error
-- FILE: t.vhd
package lib is
  signal s : bit;
  impure function plain return bit;
  impure function reads generic (type t) (x : t) return bit;
  impure function calls_plain generic (type t) (x : t) return bit;
end package;
package body lib is
  impure function plain return bit is begin return s; end function;
  impure function reads generic (type t) (x : t) return bit is
    impure function nested return bit is begin return s; end function;
  begin
    return s or nested;
  end function;
  impure function calls_plain generic (type t) (x : t) return bit is
  begin
    return plain;
  end function;
end package body;
package gp is
  generic (g : integer);
  signal gs : bit;
  impure function one return bit;
  impure function two return bit;
  impure function calls_lib return bit;
end package;
package body gp is
  impure function hidden return bit is begin return gs; end function;
  impure function one return bit is begin return gs; end function;
  impure function two return bit is begin return gs; end function;
  impure function calls_lib return bit is begin return hidden or work.lib.plain; end function;
end package body;
package holder is
  package held is new work.gp generic map (0);
  function of_lib is new work.lib.reads generic map (t => bit);
end package;
package in_values is
  generic (g : integer);
  constant c : bit := work.lib.plain;
end package;
package unit is new work.gp generic map (1);
package outer is
  generic (g : integer);
  signal os : bit;
  impure function outside return bit;
  package inner is
    generic (h : integer);
    impure function f return bit;
  end package;
  package nested is new inner generic map (1);
end package;
package body outer is
  impure function outside return bit is begin return os; end function;
  package body inner is
    impure function f return bit is begin return os or outside; end function;
  end package body;
end package body;
package around is new work.outer generic map (1);
entity e is
end entity;
use work.lib.all;
use work.holder.all;
architecture a of e is
  package mine is new work.gp generic map (2);
  package mine_around is new work.outer generic map (2);
  package mine_inner is new work.around.inner generic map (2);
  function own is new reads generic map (t => bit);
  function own_calls_plain is new calls_plain generic map (t => bit);
begin
  c1 : process (all) variable k : bit; begin k := work.unit.one; end process;
  c2 : process (all) variable k : bit; begin k := mine.calls_lib; end process;
  c3 : process (all) variable k : bit; begin k := held.two; end process;
  c4 : process (all) variable k : bit; begin k := of_lib('1'); end process;
  c5 : process (all) variable k : bit; begin k := own_calls_plain('1'); end process;
  c6 : process (all) variable k : bit; begin k := mine_inner.f; end process;
  c7 : process (all) variable k : bit; begin k := work.around.nested.f; end process;
  c8 : process (all) package pi is new work.in_values generic map (1); begin end process;
  ok_mine : process (all) variable k : bit; begin k := mine.one or mine.two; end process;
  ok_own : process (all) variable k : bit; begin k := own('1'); end process;
  ok_around : process (all) variable k : bit; begin k := mine_around.nested.f; end process;
  ok_local : process (all)
    package pi is new work.gp generic map (3);
    variable k : bit;
  begin
    k := pi.one;
  end process;
end architecture;
