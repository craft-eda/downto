-- The prefix of .all is of an access type (LRM 8.3): a scalar, a record
-- and an array object are not.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:206..211: error[DT0388]: integer is not an access type: .all selects the object an access value designates (LRM 8.3)
-- CHECK-NEXT: t.vhd:222..227: error[DT0388]: rec is not an access type: .all selects the object an access value designates (LRM 8.3)
-- CHECK-NEXT: t.vhd:240..245: error[DT0388]: string is not an access type: .all selects the object an access value designates (LRM 8.3)
-- CHECK-NEXT: t.vhd:272..277: error[DT0388]: integer is not an access type: .all selects the object an access value designates (LRM 8.3)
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
  begin
    i := i.all;
    i := r.all.n;
    s := s.all;
    report integer'image(i.all);
    wait;
  end process;
end;
