-- A port or a parameter may be named in the interface list of another
-- declaration, as a subprogram nested in its scope, and an inner object of the
-- same name is another object (LRM 6.5.6.1).
-- RUN: downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NOT: error
-- CHECK-NOT: warning
-- FILE: t.vhd
package q is
  constant n : integer := 2;
end;
use work.q.all;
entity e is
  port (u : in bit_vector(3 downto 0); v : in bit_vector(n downto 0));
end entity;
architecture r of e is
  procedure outer (n : integer) is
    procedure inner (w : bit_vector(0 to n)) is
      variable z : bit_vector(w'range);
    begin
    end;
    procedure named (n : integer; m : bit_vector(1 to work.q.n)) is
    begin
    end;
  begin
  end;
begin
  bl : block
    port (s : in bit_vector(u'range); t : in bit_vector(u'length downto 1));
    port map (u, u);
  begin
  end block;
end;
