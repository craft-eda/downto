-- The body in an architecture of a protected type that the entity declares is
-- misplaced, reported once at the declaration (LRM 5.6.3). The architecture
-- continues the region of its entity (LRM 12.1), so the methods of the
-- declaration used in the body are not reported again.
-- RUN: not downto bind a.vhd 2>&1 | FileCheck %s
-- CHECK: stop -> work.e.pt.stop@procedure
-- CHECK: a.vhd:19..21: error[DT0220]: protected type pt has no body
-- CHECK-NOT: error
-- FILE: a.vhd
entity e is
  type pt is protected
    procedure go;
    procedure stop;
  end protected;
  constant k : integer := 1;
end entity;
architecture a of e is
  type pt is protected body
    variable v : integer;
    procedure go is
    begin
      v := k;
      stop;
    end procedure;
    procedure stop is
    begin
      v := 0;
    end procedure;
  end protected body;
begin
end architecture;
