-- Packages and package bodies may nest in declarative parts.
-- RUN: downto hir e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 0 package inner
-- CHECK-NEXT: 0 constant k : (subtype integer) := 1
-- CHECK-NEXT: 1 package deeper
-- CHECK-NEXT: 0 constant d : (subtype integer) := 2
-- CHECK-NEXT: 1 package body inner
-- CHECK-NOT: {{[a-z]}}
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  package inner is
    constant k : integer := 1;
    package deeper is
      constant d : integer := 2;
    end package;
  end package;
  package body inner is
  end package body;
begin
end architecture;
