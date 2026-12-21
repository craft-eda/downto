-- The prefix of .all denotes an object of an access type (LRM 8.3): a
-- type mark, even of an access type, does not.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:128..139: error[DT0388]: integer is a type, not an object of an access type: .all selects the object an access value designates (LRM 8.3)
-- CHECK-NEXT: t.vhd:150..156: error[DT0388]: ip is a type, not an object of an access type: .all selects the object an access value designates (LRM 8.3)
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
end;
architecture a of e is
  type ip is access integer;
begin
  process
    variable i : integer;
  begin
    i := integer.all;
    i := ip.all;
    wait;
  end process;
end;
