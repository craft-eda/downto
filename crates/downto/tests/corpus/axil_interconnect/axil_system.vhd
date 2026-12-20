-- Interconnect with three register subordinates instantiated as
-- components, so that a configuration can choose their architectures.
library ieee;
use ieee.std_logic_1164.all;
library axil_lib;
use axil_lib.axil_pkg.all;

entity axil_system is
  generic (
    WAIT_STATES : natural := 1
  );
  port (
    clk    : in  std_ulogic;
    rst    : in  std_ulogic;
    m_in   : in  m2s_t;
    m_out  : out s2m_t;
    errors : out natural
  );
end entity axil_system;

architecture structural of axil_system is
  constant MAP_3 : address_map_t(0 to 2) := (
    0 => (base => x"4000_0000", mask => x"FFFF_F000"),
    1 => (base => x"4000_1000", mask => x"FFFF_F000"),
    2 => (base => x"5000_0000", mask => x"F000_0000"));

  component axil_reg_slave is
    generic (
      ID          : natural := 0;
      WAIT_STATES : natural := 0
    );
    port (
      clk   : in  std_ulogic;
      rst   : in  std_ulogic;
      s_in  : in  m2s_t;
      s_out : out s2m_t
    );
  end component axil_reg_slave;

  signal to_slaves   : m2s_array_t(MAP_3'range);
  signal from_slaves : s2m_array_t(MAP_3'range);
begin
  xbar : entity axil_lib.axil_interconnect
    generic map (REGIONS => MAP_3)
    port map (clk => clk, rst => rst, m_in => m_in, m_out => m_out,
              s_out => to_slaves, s_in => from_slaves, errors => errors);

  slaves : for i in 0 to 1 generate
    u_slave : component axil_reg_slave
      generic map (ID => i + 1, WAIT_STATES => WAIT_STATES * i)
      port map (clk => clk, rst => rst, s_in => to_slaves(i), s_out => from_slaves(i));
  end generate slaves;

  id_rom : component axil_reg_slave
    generic map (ID => 3, WAIT_STATES => 2 * WAIT_STATES)
    port map (clk => clk, rst => rst, s_in => to_slaves(2), s_out => from_slaves(2));
end architecture structural;

-- The first two subordinates are plain registers, the third is the
-- read-only identification block.
library axil_lib;

configuration axil_system_cfg of axil_system is
  for structural
    for slaves
      for u_slave : axil_reg_slave
        use entity axil_lib.axil_reg_slave(rtl);
      end for;
    end for;
    for id_rom : axil_reg_slave
      use entity axil_lib.axil_reg_slave(readonly);
    end for;
  end for;
end configuration axil_system_cfg;
