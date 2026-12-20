-- AXI4-Lite channel bundles, response codes and an address map for a
-- single-manager interconnect.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package axil_pkg is
  subtype addr_t is std_ulogic_vector(31 downto 0);
  subtype data_t is std_ulogic_vector(31 downto 0);
  subtype strb_t is std_ulogic_vector(3 downto 0);
  subtype resp_t is std_ulogic_vector(1 downto 0);

  constant RESP_OKAY   : resp_t := "00";
  constant RESP_SLVERR : resp_t := "10";
  constant RESP_DECERR : resp_t := "11";

  -- Manager to subordinate.
  type m2s_t is record
    awaddr  : addr_t;
    awvalid : std_ulogic;
    wdata   : data_t;
    wstrb   : strb_t;
    wvalid  : std_ulogic;
    bready  : std_ulogic;
    araddr  : addr_t;
    arvalid : std_ulogic;
    rready  : std_ulogic;
  end record m2s_t;

  -- Subordinate to manager.
  type s2m_t is record
    awready : std_ulogic;
    wready  : std_ulogic;
    bresp   : resp_t;
    bvalid  : std_ulogic;
    arready : std_ulogic;
    rdata   : data_t;
    rresp   : resp_t;
    rvalid  : std_ulogic;
  end record s2m_t;

  constant M2S_IDLE : m2s_t := (awaddr | araddr => (others => '0'), wdata => (others => '0'),
                                wstrb => "0000", others => '0');
  constant S2M_IDLE : s2m_t := (bresp | rresp => RESP_OKAY, rdata => (others => '0'),
                                others => '0');

  type m2s_array_t is array (natural range <>) of m2s_t;
  type s2m_array_t is array (natural range <>) of s2m_t;

  type region_t is record
    base : addr_t;
    mask : addr_t;
  end record region_t;
  type address_map_t is array (natural range <>) of region_t;

  -- Index of the region that contains addr, or -1.
  function decode(addr : addr_t; regions : address_map_t) return integer;
  function apply_strobe(old, new_data : data_t; strobe : strb_t) return data_t;
  function resp_name(resp : resp_t) return string;
end package axil_pkg;

package body axil_pkg is
  function decode(addr : addr_t; regions : address_map_t) return integer is
  begin
    for i in regions'range loop
      if (addr and regions(i).mask) = regions(i).base then
        return i;
      end if;
    end loop;
    return -1;
  end function decode;

  function apply_strobe(old, new_data : data_t; strobe : strb_t) return data_t is
    variable result : data_t := old;
  begin
    for lane in strobe'range loop
      if strobe(lane) = '1' then
        result(8 * lane + 7 downto 8 * lane) := new_data(8 * lane + 7 downto 8 * lane);
      end if;
    end loop;
    return result;
  end function apply_strobe;

  function resp_name(resp : resp_t) return string is
  begin
    case resp is
      when RESP_OKAY   => return "OKAY";
      when "01"        => return "EXOKAY";
      when RESP_SLVERR => return "SLVERR";
      when RESP_DECERR => return "DECERR";
      when others      => return "?" & to_string(resp);
    end case;
  end function resp_name;
end package body axil_pkg;
