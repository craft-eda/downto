-- An attribute of an array or of its type reads no value. An index with such
-- attributes and static operands is static, and so is the name with it: the
-- rule for an implicit sensitivity set leaves out nothing, and strict mode has
-- no error (LRM 8.1, 9.4.2, 9.4.3, 10.2, 16.2.3, DT0921).
-- RUN: downto eval --strict t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: DT0921
-- CHECK: work.e(a) architecture t.vhd
-- CHECK: work.leaf(a) architecture t.vhd
-- CHECK-NOT: DT0921
-- FILE: t.vhd
entity leaf is port (d : in bit; q : out bit); end entity;
architecture a of leaf is begin q <= d; end architecture;
entity e is
  generic (n : integer := 1);
  port (i : in integer range 0 to 3; v : in bit_vector(3 downto 0); q : out bit_vector(0 to 8); z : out bit_vector(1 downto 0));
end entity;
architecture a of e is
  type rec is record f : bit; s : bit_vector(3 downto 0); end record;
  type recs is array (natural range <>) of rec;
  signal m : recs(0 to 3);
  component cc is port (d : in bit; q : out bit); end component;
begin
  q(0) <= m(m'high).f;
  q(1) <= m(v'length - 1).f;
  process (all) begin q(2) <= m(m'subtype'low).f; z <= m(v'high).s(v'low + 1 downto 0); end process;
  parts : for k in 0 to 1 generate
    q(3 + k) <= m(n + k + v'length - 4).f;
  end generate;
  u1 : entity work.leaf port map (d => m(v'length - 1).f, q => q(5));
  u2 : cc port map (d => m(m'right).f, q => q(6));
  process begin wait until m(v'right).f = '1'; q(7) <= m(v'left).f; end process;
  q(8) <= m(m(v'length - 2).s'length - 3).f;
end architecture;
