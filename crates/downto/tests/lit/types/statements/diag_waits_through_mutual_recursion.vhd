-- Procedures that call each other are parents of each other (LRM 4.3), so
-- each reaches every wait statement of the recursion (LRM 10.2). The report
-- names the first waiting procedure met from the called one, depth first in
-- the order of the calls, whichever process comes first: the second
-- architecture has the processes of the first in the other order.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:324..326: error[DT0338]: procedure a, through procedure f, contains a wait statement
-- CHECK-NEXT: t.vhd:369..371: error[DT0338]: procedure b, through procedure d, contains a wait statement
-- CHECK-NEXT: t.vhd:703..705: error[DT0338]: procedure b, through procedure d, contains a wait statement
-- CHECK-NEXT: t.vhd:748..750: error[DT0338]: procedure a, through procedure f, contains a wait statement
-- FILE: t.vhd
entity e is end entity;
architecture x of e is
  signal s : bit;
  procedure a;
  procedure b;
  procedure d is begin wait for 1 ns; end procedure;
  procedure f is begin wait for 1 ns; end procedure;
  procedure a is begin b; d; end procedure;
  procedure b is begin a; f; end procedure;
begin
  p1 : process (s) begin
    a; end process;
  p2 : process (s) begin
    b; end process;
end architecture;
architecture y of e is
  signal s : bit;
  procedure a;
  procedure b;
  procedure d is begin wait for 1 ns; end procedure;
  procedure f is begin wait for 1 ns; end procedure;
  procedure a is begin b; d; end procedure;
  procedure b is begin a; f; end procedure;
begin
  p2 : process (s) begin
    b; end process;
  p1 : process (s) begin
    a; end process;
end architecture;
