-- In strict mode a process with `all` that calls a subprogram of the entity
-- which reads a signal is an error (LRM 11.3, 13.1, DT0920). Its set is the
-- same.
-- RUN: not downto elab --strict --top work.e t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: own: process
-- CHECK-NEXT: sensitivity all: p
-- CHECK: direct: process
-- CHECK-NEXT: sensitivity all: p
-- CHECK: indirect: process
-- CHECK-NEXT: sensitivity all: x, s, p
-- CHECK: error[DT0920]: function port_reader of entity work.e reads the signal p,
-- CHECK: error[DT0920]: function deep of entity work.e reads the signal s,
-- CHECK: error[DT0920]: function of_instance of entity work.e reads the signal gs,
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
