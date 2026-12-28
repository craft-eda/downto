-- A foreign subprogram has the value of the attribute in place of statements, and needs
-- no body (DS-10, LRM 4.3, 20.2.4). The specification is of the subprograms declared
-- before it (LRM 7.2) that its signature selects, here by an attribute name (LRM 4.5.3).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: call subprogram 0(s)
-- CHECK: call subprogram 1(1)
-- CHECK: call subprogram 2(1.0)
-- CHECK: call subprogram 4(subprogram 3(s))
-- CHECK: call subprogram 5(1)
-- CHECK: subprogram 0: procedure work.top(sim).p[std.standard.bit] in block 0 at
-- CHECK-NEXT: parameter x : constant in type 0 at
-- CHECK-NEXT: foreign "lib bit"
-- CHECK-NEXT: subprogram 1: procedure work.top(sim).p[std.standard.integer] in block 0 at
-- CHECK-NEXT: parameter x : constant in type 3 at
-- CHECK-NEXT: foreign "lib integer"
-- CHECK-NEXT: subprogram 2: procedure work.top(sim).p[std.standard.real] in block 0 at
-- CHECK-NEXT: parameter x : constant in type 4 at
-- CHECK-NEXT: subprogram 3: function work.top(sim).f[std.standard.bit return std.standard.bit] return type 0 in block 0 at
-- CHECK-NEXT: parameter x : constant in type 0 at
-- CHECK-NEXT: foreign "lib f"
-- CHECK-NEXT: subprogram 4: procedure work.top(sim).q[std.standard.bit] in block 0 at
-- CHECK-NEXT: parameter x : constant in type 0 at
-- CHECK-NEXT: foreign "lib q"
-- CHECK-NEXT: subprogram 5: procedure work.top(sim).q[std.standard.integer] in block 0 at
-- CHECK-NEXT: parameter x : constant in type 3 at
-- CHECK-NOT: error
-- CHECK-NOT: DT0600
-- FILE: t.vhd
entity top is
end entity;
architecture sim of top is
  signal s : bit;
  procedure p(x : in bit);
  procedure p(x : in integer);
  attribute foreign of p [s'subtype] : procedure is "lib bit";
  attribute foreign of p [integer] : procedure is "lib integer";
  procedure p(x : in real) is begin end procedure;
  function f(x : bit) return bit;
  attribute foreign of f : function is "lib f";
  procedure q(x : in bit) is begin end procedure;
  attribute foreign of q : procedure is "lib q";
  procedure q(x : in integer) is begin end procedure;
begin
  process begin
    p(s); p(1); p(1.0); q(f(s)); q(1);
    wait;
  end process;
end architecture;
