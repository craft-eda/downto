-- Procedure calls: the arguments in the order of the parameters, whatever
-- the order of the source, the default of one left out, and the predefined
-- procedures of a file type (DS-9, LRM 5.5.2, 6.5.6.3, 6.5.7.3, 10.7). A
-- method has its protected object as a prefix (LRM 5.6.2). The bodies
-- of the callees come after the processes, and those of methods are not lowered
-- (DS-10, DS-12). A subprogram of std.env has no body and names what it is with
-- FOREIGN (LRM 16.5, 20.1).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process p in block 0: process on list clk at
-- CHECK-NEXT: file f : type 4 at
-- CHECK-NEXT: variable status : type 5 at
-- CHECK-NEXT: variable i : type 3 at
-- CHECK-NEXT: variable w : type 6 at
-- CHECK-NEXT: call subprogram 0()
-- CHECK-NEXT: first: call subprogram 1(clk, s, 3, i)
-- CHECK-NEXT: call subprogram 1(clk, s, 7, i)
-- CHECK-NEXT: call subprogram 1(clk, s, 7, i)
-- CHECK-NEXT: call c.unknown 0(1)
-- CHECK-NEXT: call c.unknown 0(n)
-- CHECK-NEXT: call file_open(f, "numbers" (1 to 7), read_mode)
-- CHECK-NEXT: call file_open(status, f, "numbers" (1 to 7), read_mode)
-- CHECK-NEXT: while (not endfile(f)) : type 13 loop
-- CHECK-NEXT: call read(f, i)
-- CHECK-NEXT: call write(f, (i + 1))
-- CHECK-NEXT: call file_close(f)
-- CHECK-NEXT: i := c.unknown 1() : type 1
-- CHECK-NEXT: call subprogram 2(2)
-- CHECK-NEXT: subprogram 0: procedure work.top(rtl).none[] in block 0 at
-- CHECK-NEXT: subprogram 1: procedure work.top(rtl).both[std.standard.bit, std.standard.bit, std.standard.integer, std.standard.integer] in block 0 at
-- CHECK-NEXT: parameter x : signal in type 0 at
-- CHECK-NEXT: parameter y : signal out type 0 at
-- CHECK-NEXT: parameter k : constant in type 3 at
-- CHECK-NEXT: parameter z : variable out type 3 at
-- CHECK-NEXT: y <= x
-- CHECK-NEXT: z := k
-- CHECK-NEXT: subprogram 2: procedure std.env.stop[std.standard.integer] at
-- CHECK-NEXT: parameter status : constant in type 3 at
-- CHECK-NEXT: foreign "downto:intrinsic std.env.stop [integer]"
-- CHECK: t.vhd:{{[0-9.]+}}: warning[DT0600]: subprogram up is a method of a protected type, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: subprogram value is a method of a protected type, which is not lowered (in work.top(rtl))
-- FILE: t.vhd
package counting is
  type counter is protected
    procedure up(by : natural := 1);
    impure function value return natural;
  end protected;
end package;
package body counting is
  type counter is protected body
    variable n : natural;
    procedure up(by : natural := 1) is
    begin
      n := n + by;
    end procedure;
    impure function value return natural is
    begin
      return n;
    end function;
  end protected body;
end package body;
use work.counting.all;
use std.env.all;
entity top is
  port (clk : in bit; n : in natural);
end entity;
architecture rtl of top is
  signal s : bit;
  shared variable c : counter;
  procedure both(signal x : in bit; signal y : out bit; k : integer := 7; variable z : out integer) is
  begin
    y <= x;
    z := k;
  end procedure;
  procedure none is
  begin
  end procedure;
begin
  p : process (clk)
    type numbers is file of integer;
    file f : numbers;
    variable status : file_open_status;
    variable i : integer;
    variable w : bit_vector(1 to 4);
  begin
    none;
    first : both(clk, s, 3, i);
    both(z => i, y => s, x => clk);
    both(clk, s, open, i);
    c.up;
    c.up(by => n);
    file_open(f, "numbers", read_mode);
    file_open(status, f, external_name => "numbers");
    while not endfile(f) loop
      read(f, i);
    end loop;
    write(f => f, value => i + 1);
    file_close(f);
    i := c.value;
    stop(2);
  end process;
end architecture;
