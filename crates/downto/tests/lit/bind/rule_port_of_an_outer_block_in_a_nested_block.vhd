-- The port list of a nested block may name the ports of the block around it,
-- which are of another interface list (LRM 6.5.6.1).
-- RUN: downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NOT: error
-- CHECK-NOT: warning
-- FILE: t.vhd
entity e is
end entity;
architecture a of e is
  signal u : bit_vector(3 downto 0);
begin
  outer : block
    port (s : in bit_vector(3 downto 0));
    port map (u);
  begin
    inner : block
      port (t : in bit_vector(s'range));
      port map (s);
    begin
    end block;
  end block;
end architecture;
