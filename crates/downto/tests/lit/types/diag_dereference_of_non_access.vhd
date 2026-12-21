-- The prefix of .all is of an access type (LRM 8.3): a scalar, a record
-- and an array object are not. An access value whose designated type does
-- not fit is a type mismatch, not DT0388.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:258..263: error[DT0388]: integer is not an access type: .all selects the object an access value designates (LRM 8.3)
-- CHECK-NEXT: t.vhd:274..279: error[DT0388]: rec is not an access type: .all selects the object an access value designates (LRM 8.3)
-- CHECK-NEXT: t.vhd:292..297: error[DT0388]: string is not an access type: .all selects the object an access value designates (LRM 8.3)
-- CHECK-NEXT: t.vhd:324..329: error[DT0388]: integer is not an access type: .all selects the object an access value designates (LRM 8.3)
-- CHECK-NEXT: t.vhd:341..346: error[DT0302]: expression of type integer where type string is required
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
end;
architecture a of e is
  type rec is record
    n : integer;
  end record;
begin
  process
    variable i : integer;
    variable r : rec;
    variable s : string(1 to 3);
    type ip is access integer;
    variable p : ip;
  begin
    i := i.all;
    i := r.all.n;
    s := s.all;
    report integer'image(i.all);
    s := p.all;
    wait;
  end process;
end;
