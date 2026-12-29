-- An entity declaration is another design unit than its architectures (LRM
-- 13.1), so a process of an architecture with `all` cannot be a parent of a
-- subprogram of the entity that reads a signal (11.3): the deviation DT0920, an
-- error in strict mode, once for each process, at the first call that leads to
-- such a subprogram. A subprogram of an instance that the entity declares is
-- one of the entity (4.9). A process of the entity itself has no error.
-- RUN: not downto eval --strict t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: error[DT0920]: function port_reader of entity work.e reads the signal p, so a process of another design unit with the sensitivity list all cannot call it (LRM 11.3)
-- CHECK-NEXT: note: the signal is read here
-- CHECK-NEXT: error[DT0920]: function deep of entity work.e reads the signal s, so a process of another design unit with the sensitivity list all cannot call it through function through (LRM 11.3)
-- CHECK-NEXT: note: the signal is read here
-- CHECK-NEXT: error[DT0920]: function of_instance of entity work.e reads the signal gs, so a process of another design unit with the sensitivity list all cannot call it (LRM 11.3)
-- CHECK-NEXT: note: the signal is read here
-- CHECK-NOT: error
-- FILE: t.vhd
package lib is
  impure function nothing return bit;
end package;
package body lib is
  impure function nothing return bit is begin return '0'; end function;
end package body;
entity e is
  port (p : in bit);
  signal s : bit;
  package gp is
    generic (n : integer);
    signal gs : bit;
    impure function of_instance return bit;
  end package;
  package body gp is
    impure function of_instance return bit is begin return gs; end function;
  end package body;
  package pi is new gp generic map (1);
  impure function port_reader return bit is begin return p; end function;
  impure function deep return bit is begin return port_reader or s; end function;
  impure function calls_lib return bit is begin return work.lib.nothing; end function;
begin
  own : process (all) begin assert port_reader = '0'; end process;
end entity;
architecture a of e is
  signal x : bit;
  impure function through return bit is begin return x or deep; end function;
begin
  direct : process (all) variable k : bit; begin k := port_reader; end process;
  indirect : process (all) variable k : bit; begin k := calls_lib; k := through; k := deep; end process;
  instance : process (all) variable k : bit; begin k := pi.of_instance; end process;
  list : process (p) variable k : bit; begin k := port_reader; end process;
end architecture;
