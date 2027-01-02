-- Calls that no item stands for (WS-9, WS-12). A wait statement in a procedure is one
-- of the process (`wait`, LRM 10.2). A function whose effect is more than its result
-- has `side_effect`, as has a file that a body uses, and an attribute there has the
-- reason of any other. A signal read in a body is one that the process has to wait for
-- (`sensitivity`, LRM 10.2, 11.3). A recursion that static values do not end has
-- `limit`, and a loop that only a `return` behind a signal leaves `loop`. The others
-- have `unknown`: a composite variable that the procedure reaches in two ways, one of
-- them an assignment (LRM 4.2.2.2), a function that can end without a value (LRM
-- 10.13), values with different index ranges that one call can return, a call in the
-- condition of a wait statement, and a procedure that drives a signal and is not
-- called, beside or in one that is (LRM 14.7.2), or an instance of a generic one.
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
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
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (side_effect) at t.vhd:{{[0-9.]+}}: a function assigns to k, which is not its own
-- CHECK-NEXT: without item: y(24)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (side_effect) at t.vhd:{{[0-9.]+}}: a function assigns to k, which is not its own
-- CHECK-NEXT: without item: y(27)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (side_effect) at t.vhd:{{[0-9.]+}}: a function assigns to y(25), which is not its own
-- CHECK-NEXT: without item: y(26), y(25)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (side_effect) at t.vhd:{{[0-9.]+}}: a predefined procedure has an effect outside the process
-- CHECK-NEXT: without item: y(3)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (side_effect) at t.vhd:{{[0-9.]+}}: an access value, a file or a protected object is used
-- CHECK-NEXT: without item: y(4)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (sensitivity) at t.vhd:{{[0-9.]+}}: the process does not wait for b
-- CHECK-NEXT: without item: y(5)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (limit) at t.vhd:{{[0-9.]+}}: the process takes more than 1048576 steps to execute
-- CHECK-NEXT: without item: n
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (loop) at t.vhd:{{[0-9.]+}}: the loop has no end that static values decide about
-- CHECK-NEXT: without item: m
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: two parameters are associated with the same variable, so that the result depends on how they are passed (LRM 4.2.2.2)
-- CHECK-NEXT: without item: y(6 to 9)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: x(0) is also a parameter of the call, so that the result depends on how that is passed (LRM 4.2.2.2)
-- CHECK-NEXT: without item: y(10 to 13)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: x(1) is also a parameter of the call, so that the result depends on how that is passed (LRM 4.2.2.2)
-- CHECK-NEXT: without item: y(17 to 20)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: x(1) is also a parameter of the call, so that the result depends on how that is passed (LRM 4.2.2.2)
-- CHECK-NEXT: without item: y(21)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: two parameters are associated with the same variable, so that the result depends on how they are passed (LRM 4.2.2.2)
-- CHECK-NEXT: without item: y(22)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the function can end without a return statement, which is an error (LRM 10.13)
-- CHECK-NEXT: without item: y(14)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a function that returns values with different index ranges is not lowered by this version of the stage
-- CHECK-NEXT: without item: y(15)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a process that declares a subprogram with an assignment to a signal or a call of a procedure and does not call it is not lowered by this version of the stage
-- CHECK-NEXT: without item: y(28)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a process that declares a subprogram with an assignment to a signal or a call of a procedure and does not call it is not lowered by this version of the stage
-- CHECK-NEXT: without item: y(30)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a call in this place is not lowered by this version of the stage
-- CHECK-NEXT: without item: y(16)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (attribute) at t.vhd:{{[0-9.]+}}: the attribute last_value reads an earlier value outside an edge
-- CHECK-NEXT: without item: y(23)
-- CHECK-NEXT: process inside in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a process that declares a subprogram with an assignment to a signal or a call of a procedure and does not call it is not lowered by this version of the stage
-- CHECK-NEXT: without item: y(31)
-- CHECK-NEXT: sources of c: unknown; unresolved
-- CHECK-NEXT: sources of a: unknown; unresolved
-- CHECK-NEXT: sources of b: unknown; unresolved
-- CHECK-NEXT: sources of v: unknown; unresolved
-- CHECK-NEXT: sources of i: unknown; unresolved
-- CHECK-NEXT: sources of y: process 0, process 1, process 3, process 4, process 5, process 6, process 7, process 8, process 9, process 12, process 13, process 14, process 15, process 16, process 17, process 18, process 19, process 20, process 21, process 22, process 23, unknown; unresolved
-- CHECK-NEXT: sources of n: process 10, unknown; unresolved
-- CHECK-NEXT: sources of m: process 11, unknown; unresolved
-- FILE: t.vhd
entity top is
  port (c, a, b : in bit; v : in bit_vector(3 downto 0); i : in integer range 0 to 3);
end entity;
architecture rtl of top is
  type numbers is file of integer;
  file log : numbers;
  signal y : bit_vector(0 to 31);
  signal n, m : integer;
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
  function search(x : bit) return natural is
    variable k : natural := 0;
  begin
    loop
      if x = '1' then
        return k;
      end if;
      k := (k + 1) mod 1000;
    end loop;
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
  -- The variable is one of the procedure around the function.
  process (all)
    procedure steps(signal q : out bit) is
      variable k : bit := a;
      impure function next_one return bit is begin k := not k; return k; end function;
    begin
      q <= next_one;
    end procedure;
  begin
    y(24) <= a;
    steps(y(24));
  end process;
  -- An assertion executes the function too.
  process (all)
    variable k : bit;
    impure function next_one return bit is begin k := not k; return k; end function;
  begin
    k := a;
    assert next_one = '1';
    y(27) <= k;
  end process;
  process (all)
    impure function driven return bit is begin y(25) <= a; return b; end function;
  begin
    y(26) <= driven;
  end process;
  process (all) begin y(3) <= a; logs(i); end process;
  reads(log, y(4));
  process (a)
    impure function other(x : bit) return bit is begin return x and b; end function;
  begin
    y(5) <= other(a);
  end process;
  process (all) begin n <= down(i); end process;
  process (all) begin m <= search(a); end process;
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
  -- A read of the variable, whose parameter is assigned.
  process (all)
    variable x : bit_vector(3 downto 0);
    procedure flip(variable z : inout bit_vector) is
    begin
      z(1) := '1';
      z(0) := x(1);
    end procedure;
  begin
    x := v;
    flip(x);
    y(17 to 20) <= x;
  end process;
  -- An assignment to it, whose parameter is read.
  process (all)
    variable x : bit_vector(3 downto 0);
    procedure see(z : bit_vector; variable r : out bit) is
    begin
      x(1) := '1';
      r := z(1);
    end procedure;
    variable r : bit;
  begin
    x := v;
    see(x, r);
    y(21) <= r;
  end process;
  -- Two copies of a scalar go back in no order.
  process (all)
    variable k : bit;
    procedure both(variable r, s : inout bit) is
    begin
      r := '0';
      s := '1';
    end procedure;
  begin
    k := a;
    both(k, k);
    y(22) <= k;
  end process;
  process (all) begin y(14) <= sometimes(a); end process;
  process (all) begin y(15) <= either(a, v)(0); end process;
  process (all)
    procedure one is begin y(28) <= a; end procedure;
    procedure other is begin y(29) <= a; end procedure;
  begin
    one;
  end process;
  process (all)
    procedure generic_note generic (n : natural) parameter (x : bit) is begin null; end procedure;
    procedure note is new generic_note generic map (1);
  begin
    y(30) <= a;
  end process;
  process begin wait until sometimes(c) = '1'; y(16) <= a; end process;
  last(c, y(23));
  inside : process (all)
    procedure outer is
      procedure never is
      begin
        y(31) <= b;
      end procedure;
    begin
      y(31) <= a;
    end procedure;
  begin
    outer;
  end process;
end architecture;
