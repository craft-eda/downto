-- The type of an aggregate target is that of the values assigned, and must be
-- composite (LRM 10.5.2.1, 10.6.2.1): a value of a scalar or an access type is
-- an error, one for each value, in a variable and a signal assignment, simple,
-- conditional, selected and concurrent. That a literal has several scalar
-- types does not matter. A value with an error of its own has only that.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:163..166: error[DT0302]: expression of type bit or character where a composite type is required, as the target is an aggregate (LRM 10.5.2.1)
-- CHECK-NEXT: t.vhd:180..181: error[DT0302]: expression of type integer where a composite type is required, as the target is an aggregate (LRM 10.5.2.1)
-- CHECK-NEXT: t.vhd:195..196: error[DT0302]: expression of type universal_integer where a composite type is required, as the target is an aggregate (LRM 10.5.2.1)
-- CHECK-NEXT: t.vhd:209..210: error[DT0302]: expression of type universal_integer where a composite type is required, as the target is an aggregate (LRM 10.5.2.1)
-- CHECK-NEXT: t.vhd:238..239: error[DT0302]: expression of type universal_integer where a composite type is required, as the target is an aggregate (LRM 10.5.2.1)
-- CHECK-NEXT: t.vhd:251..252: error[DT0302]: expression of type universal_integer where a composite type is required, as the target is an aggregate (LRM 10.5.2.1)
-- CHECK-NEXT: t.vhd:374..375: error[DT0302]: expression of type universal_integer where a composite type is required, as the target is an aggregate (LRM 10.6.2.1)
-- CHECK-NEXT: t.vhd:391..392: error[DT0302]: expression of type integer where a composite type is required, as the target is an aggregate (LRM 10.6.2.1)
-- CHECK-NEXT: t.vhd:408..413: error[DT0302]: expression of type integer where a composite type is required, as the target is an aggregate (LRM 10.6.2.1)
-- CHECK-NEXT: t.vhd:429..432: error[DT0302]: expression of type universal_real where a composite type is required, as the target is an aggregate (LRM 10.6.2.1)
-- CHECK-NEXT: t.vhd:448..451: error[DT0302]: expression of type bit or character where a composite type is required, as the target is an aggregate (LRM 10.6.2.1)
-- CHECK-NEXT: t.vhd:467..468: error[DT0302]: expression of type bit where a composite type is required, as the target is an aggregate (LRM 10.6.2.1)
-- CHECK-NEXT: t.vhd:494..495: error[DT0302]: expression of type bit where a composite type is required, as the target is an aggregate (LRM 10.6.2.1)
-- CHECK-NEXT: t.vhd:511..512: error[DT0302]: expression of type acc where a composite type is required, as the target is an aggregate (LRM 10.6.2.1)
-- CHECK-NEXT: t.vhd:54..57: note: type of the expression declared here
-- CHECK-NEXT: t.vhd:528..532: error[DT0302]: expression of type an access value where a composite type is required, as the target is an aggregate (LRM 10.6.2.1)
-- CHECK-NEXT: t.vhd:548..549: error[DT0302]: expression of type universal_integer where a composite type is required, as the target is an aggregate (LRM 10.6.2.1)
-- CHECK-NEXT: t.vhd:562..563: error[DT0302]: expression of type universal_integer where a composite type is required, as the target is an aggregate (LRM 10.6.2.1)
-- CHECK-NEXT: t.vhd:584..585: error[DT0302]: expression of type universal_integer where a composite type is required, as the target is an aggregate (LRM 10.6.2.1)
-- CHECK-NEXT: t.vhd:601..602: error[DT0302]: expression of type bit where a composite type is required, as the target is an aggregate (LRM 10.5.2.1)
-- CHECK-NEXT: t.vhd:615..618: error[DT0302]: expression of type bit or character where a composite type is required, as the target is an aggregate (LRM 10.5.2.1)
-- CHECK-NEXT: t.vhd:645..651: error[DT0206]: nosuch is not declared
-- CHECK-NEXT: t.vhd:667..675: error[DT0315]: no visible operator "+" accepts universal_integer, boolean
-- CHECK-NOT: error
-- CHECK-NOT: warning
-- FILE: t.vhd
entity e is end entity;
architecture a of e is
  type acc is access integer;
  signal s, t : bit;
  signal i, j : integer;
  signal b : boolean;
begin
  (s, t) <= '1';
  (i, j) <= i;
  (i, j) <= 1 when b else 2;
  with b select (i, j) <= 3 when true, 4 when others;
  process
    variable p, q : integer;
    variable c, d : bit;
    variable x : acc;
  begin
    (p, q) := 1;
    (p, q) := p;
    (p, q) := p + 1;
    (p, q) := 1.5;
    (c, d) := '1';
    (c, d) := c;
    (0 => c, 1 => d) := d;
    (p, q) := x;
    (p, q) := null;
    (p, q) := 5 when b else 6;
    ((p, q), c) := 7;
    (s, t) <= s after 1 ns, '0' after 2 ns;
    (p, q) := nosuch;
    (p, q) := 1 + true;
    wait;
  end process;
end architecture;
