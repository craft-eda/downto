-- The implicit signal GUARD of a guarded block may be read: on the right
-- of an assignment, for a signal parameter of mode in and for a port of
-- mode in (LRM 11.2). NVC 1.23.1 and GHDL 6.1.0 accept it.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e(a) architecture t.vhd
-- CHECK-NOT: error
-- FILE: t.vhd
entity sub is
  port (i : in boolean);
end;
architecture a of sub is
begin
end;
entity e is
end;
architecture a of e is
  signal s : bit;
  signal g : boolean;
  procedure look (signal x : in boolean) is
  begin
    assert x;
  end procedure;
begin
  b : block (s = '1')
  begin
    -- The implicit GUARD is read, never driven.
    g <= guard;
    look(guard);
    u1 : entity work.sub port map (i => guard);
  end block;
end;
