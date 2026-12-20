-- Wishbone classic bus records, shared by the RAM slave, the arbiter and
-- the bus-functional procedures.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package wb_pkg is
  subtype word_t is std_ulogic_vector(31 downto 0);
  subtype sel_t is std_ulogic_vector(3 downto 0);
  subtype wb_addr_t is unsigned(15 downto 0);

  type wb_m2s_t is record
    cyc : std_ulogic;
    stb : std_ulogic;
    we  : std_ulogic;
    adr : wb_addr_t;
    dat : word_t;
    sel : sel_t;
  end record wb_m2s_t;

  type wb_s2m_t is record
    ack : std_ulogic;
    err : std_ulogic;
    dat : word_t;
  end record wb_s2m_t;

  type wb_m2s_array is array (natural range <>) of wb_m2s_t;
  type wb_s2m_array is array (natural range <>) of wb_s2m_t;

  constant WB_M2S_IDLE : wb_m2s_t := (
    cyc => '0', stb => '0', we => '0', adr => (others => '0'),
    dat => (others => '0'), sel => (others => '0'));
  constant WB_S2M_IDLE : wb_s2m_t := (ack => '0', err => '0', dat => (others => '0'));

  -- Merge write data into an old word under byte selects.
  function merge(old : word_t; data : word_t; sel : sel_t) return word_t;
end package wb_pkg;

package body wb_pkg is
  function merge(old : word_t; data : word_t; sel : sel_t) return word_t is
    variable r : word_t := old;
  begin
    for b in sel'range loop
      if sel(b) = '1' then
        r(8 * b + 7 downto 8 * b) := data(8 * b + 7 downto 8 * b);
      end if;
    end loop;
    return r;
  end function merge;
end package body wb_pkg;

-- Context for every unit that talks Wishbone.
context wb_ctx is
  library ieee;
  use ieee.std_logic_1164.all;
  use ieee.numeric_std.all;
  library wb_lib;
  use wb_lib.wb_pkg.all;
end context wb_ctx;
