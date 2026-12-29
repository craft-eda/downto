-- Calls that no item stands for (WS-9, WS-12). A wait statement in a procedure is one
-- of the process (`wait`, LRM 10.2). A function whose effect is more than its result
-- has `side_effect`, as has a file that a body uses, and an attribute
-- there has the reason of any other. A signal read in a body is one that the process
-- has to wait for (`sensitivity`, LRM 10.2, 11.3). A recursion that static values do
-- not end has `limit`. The others have `unknown`: a composite variable that the
-- procedure reaches in two ways, one of them an assignment (LRM 4.2.2.2), a function
-- that can end without a value (LRM 10.13), values with different index ranges that
-- one call can return, and a call in the condition of a wait statement.
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: file log : type 5 at t.vhd:{{[0-9.]+}}
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (wait) at t.vhd:{{[0-9.]+}}: the process waits in a procedure
-- CHECK-NEXT: without item: y(0)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (wait) at t.vhd:{{[0-9.]+}}: the process waits in a procedure
-- CHECK-NEXT: without item: y(1)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (wait) at t.vhd:{{[0-9.]+}}: the process waits in a procedure
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (side_effect) at t.vhd:{{[0-9.]+}}: a function assigns to k, which is not its own
-- CHECK-NEXT: without item: y(2)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (side_effect) at t.vhd:{{[0-9.]+}}: a predefined procedure has an effect outside the process
-- CHECK-NEXT: without item: y(3)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (side_effect) at t.vhd:{{[0-9.]+}}: an access value, a file or a protected object is used
-- CHECK-NEXT: without item: y(4)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (sensitivity) at t.vhd:{{[0-9.]+}}: the process does not wait for b
-- CHECK-NEXT: without item: y(5)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (limit) at t.vhd:{{[0-9.]+}}: the process takes more than 1048576 steps to execute
-- CHECK-NEXT: without item: n
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: two parameters are associated with the same variable, so that the result depends on how they are passed (LRM 4.2.2.2)
-- CHECK-NEXT: without item: y(6 to 9)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: x(0) is also a parameter of the call, so that the result depends on how that is passed (LRM 4.2.2.2)
-- CHECK-NEXT: without item: y(10 to 13)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the function can end without a return statement, which is an error (LRM 10.13)
-- CHECK-NEXT: without item: y(14)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a function that returns values with different index ranges is not lowered by this version of the stage
-- CHECK-NEXT: without item: y(15)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a call in this place is not lowered by this version of the stage
-- CHECK-NEXT: without item: y(16)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (attribute) at t.vhd:{{[0-9.]+}}: the attribute last_value reads an earlier value outside an edge
-- CHECK-NEXT: without item: y(17)
-- CHECK-NEXT: not yet emitted: sources of signals (WS-10)
-- FILE: t.vhd
entity top is
  port (c, a, b : in bit; v : in bit_vector(3 downto 0); i : in integer range 0 to 3);
end entity;
architecture rtl of top is
  type numbers is file of integer;
  file log : numbers;
  signal y : bit_vector(0 to 17);
  signal n : integer;
  procedure waits(signal c : in bit) is
  begin
    wait until c = '1';
  end procedure;
  procedure logs(x : integer) is
  begin
    write(log, x);
  end procedure;
  procedure reads(file f : numbers; signal q : out bit) is
  begin
    if endfile(f) then
      q <= '1';
    end if;
  end procedure;
  function down(n : natural) return natural is
  begin
    if n = 0 then
      return 0;
    end if;
    return down(n - 1);
  end function;
  procedure move(variable x : in bit_vector; variable y : out bit_vector) is
  begin
    for i in x'range loop
      y(i) := not x(i);
    end loop;
  end procedure;
  function sometimes(x : bit) return bit is
  begin
    if x = '1' then
      return x;
    end if;
  end function;
  function either(x : bit; v : bit_vector) return bit_vector is
  begin
    if x = '1' then
      return v;
    end if;
    return "0011";
  end function;
  procedure last(signal c : in bit; signal q : out bit) is
  begin
    q <= c'last_value;
  end procedure;
begin
  process begin y(0) <= a; waits(c); end process;
  process begin waits(c); y(1) <= a; wait on c; end process;
  waits(c);
  process (all)
    variable k : bit;
    impure function next_one return bit is begin k := not k; return k; end function;
  begin
    k := a;
    y(2) <= next_one;
  end process;
  process (all) begin y(3) <= a; logs(i); end process;
  reads(log, y(4));
  process (a)
    impure function other(x : bit) return bit is begin return x and b; end function;
  begin
    y(5) <= other(a);
  end process;
  process (all) begin n <= down(i); end process;
  process (all)
    variable x : bit_vector(3 downto 0);
  begin
    x := v;
    move(x, x);
    y(6 to 9) <= x;
  end process;
  process (all)
    variable x : bit_vector(3 downto 0);
    procedure flip(variable z : inout bit_vector) is
    begin
      x(0) := '1';
      z(1) := z(0);
    end procedure;
  begin
    x := v;
    flip(x);
    y(10 to 13) <= x;
  end process;
  process (all) begin y(14) <= sometimes(a); end process;
  process (all) begin y(15) <= either(a, v)(0); end process;
  process begin wait until sometimes(c) = '1'; y(16) <= a; end process;
  last(c, y(17));
end architecture;
