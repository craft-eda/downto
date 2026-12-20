library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package axi_lite_pkg is
  constant ADDR_WIDTH : positive := 12;
  constant DATA_WIDTH : positive := 32;
  constant STRB_WIDTH : positive := DATA_WIDTH / 8;

  subtype addr_t is std_ulogic_vector(ADDR_WIDTH - 1 downto 0);
  subtype data_t is std_ulogic_vector(DATA_WIDTH - 1 downto 0);
  subtype strb_t is std_ulogic_vector(STRB_WIDTH - 1 downto 0);
  subtype resp_t is std_ulogic_vector(1 downto 0);

  constant RESP_OKAY   : resp_t := "00";
  constant RESP_SLVERR : resp_t := "10";
  constant RESP_DECERR : resp_t := "11";

  type aw_t is record
    addr  : addr_t;
    prot  : std_ulogic_vector(2 downto 0);
    valid : std_ulogic;
  end record;

  type w_t is record
    data  : data_t;
    strb  : strb_t;
    valid : std_ulogic;
  end record;

  type b_t is record
    resp  : resp_t;
    valid : std_ulogic;
  end record;

  type ar_t is record
    addr  : addr_t;
    prot  : std_ulogic_vector(2 downto 0);
    valid : std_ulogic;
  end record;

  type r_t is record
    data  : data_t;
    resp  : resp_t;
    valid : std_ulogic;
  end record;

  type axi_m2s_t is record
    aw     : aw_t;
    w      : w_t;
    bready : std_ulogic;
    ar     : ar_t;
    rready : std_ulogic;
  end record;

  type axi_s2m_t is record
    awready : std_ulogic;
    wready  : std_ulogic;
    b       : b_t;
    arready : std_ulogic;
    r       : r_t;
  end record;

  constant AXI_M2S_IDLE : axi_m2s_t := (
    aw     => (addr => (others => '0'), prot => "000", valid => '0'),
    w      => (data => (others => '0'), strb => (others => '0'), valid => '0'),
    bready => '0',
    ar     => (addr => (others => '0'), prot => "000", valid => '0'),
    rready => '0');

  type access_t is (RW, RO, WO, W1C);

  -- 2008: record element whose array bounds come from the object.
  type field_t is record
    name   : string;
    offset : natural;
    mode   : access_t;
    reset  : data_t;
  end record;

  function apply_strobe(old : data_t; new_data : data_t; strb : strb_t) return data_t;
  function word_index(addr : addr_t) return natural;
end package axi_lite_pkg;

package body axi_lite_pkg is
  function apply_strobe(old : data_t; new_data : data_t; strb : strb_t) return data_t is
    variable result : data_t := old;
  begin
    for lane in strb'range loop
      if strb(lane) = '1' then
        result(8 * lane + 7 downto 8 * lane) := new_data(8 * lane + 7 downto 8 * lane);
      end if;
    end loop;
    return result;
  end function;

  function word_index(addr : addr_t) return natural is
  begin
    return to_integer(unsigned(addr(addr'high downto 2)));
  end function;
end package body axi_lite_pkg;
