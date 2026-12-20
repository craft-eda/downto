library ieee;
use ieee.std_logic_1164.all;
use work.axis_pkg.all;

entity axis_width_conv is
  generic (
    IN_BYTES  : positive := 4;
    OUT_BYTES : positive := 1
  );
  port (
    clk      : in  std_ulogic;
    rst      : in  std_ulogic;
    s_tdata  : in  std_ulogic_vector(8 * IN_BYTES - 1 downto 0);
    s_tkeep  : in  std_ulogic_vector(IN_BYTES - 1 downto 0);
    s_tlast  : in  std_ulogic;
    s_tvalid : in  std_ulogic;
    s_tready : out std_ulogic;
    m_tdata  : out std_ulogic_vector(8 * OUT_BYTES - 1 downto 0);
    m_tkeep  : out std_ulogic_vector(OUT_BYTES - 1 downto 0);
    m_tlast  : out std_ulogic;
    m_tvalid : out std_ulogic;
    m_tready : in  std_ulogic
  );
end entity axis_width_conv;

architecture rtl of axis_width_conv is
  constant DIR : direction_t := direction(IN_BYTES, OUT_BYTES);
  constant N   : positive    := ratio(IN_BYTES, OUT_BYTES);
begin
  conv : case DIR generate
    when through : PASSTHROUGH =>
      m_tdata  <= s_tdata;
      m_tkeep  <= s_tkeep;
      m_tlast  <= s_tlast;
      m_tvalid <= s_tvalid;
      s_tready <= m_tready;

    when up : UPSIZE =>
      signal data  : std_ulogic_vector(m_tdata'range);
      signal keep  : std_ulogic_vector(m_tkeep'range);
      signal slot  : natural range 0 to N - 1;
      signal full  : std_ulogic;
      signal last  : std_ulogic;
    begin
      s_tready <= not full or m_tready;
      m_tdata  <= data;
      m_tkeep  <= keep;
      m_tlast  <= last;
      m_tvalid <= full;

      process (clk) is
      begin
        if rising_edge(clk) then
          if full = '1' and m_tready = '1' then
            full <= '0';
          end if;
          if rst = '1' then
            slot <= 0;
            full <= '0';
          elsif s_tvalid = '1' and (full = '0' or m_tready = '1') then
            if slot = 0 then
              keep <= (others => '0');
            end if;
            data(8 * IN_BYTES * (slot + 1) - 1 downto 8 * IN_BYTES * slot) <= s_tdata;
            keep(IN_BYTES * (slot + 1) - 1 downto IN_BYTES * slot) <= s_tkeep;
            last <= s_tlast;
            if slot = N - 1 or s_tlast = '1' then
              slot <= 0;
              full <= '1';
            else
              slot <= slot + 1;
            end if;
          end if;
        end if;
      end process;

    when down : DOWNSIZE =>
      type lanes_t is array (0 to N - 1) of std_ulogic_vector(8 * OUT_BYTES - 1 downto 0);
      type keeps_t is array (0 to N - 1) of std_ulogic_vector(OUT_BYTES - 1 downto 0);
      signal lanes : lanes_t;
      signal keeps : keeps_t;
      signal slot  : natural range 0 to N - 1;
      signal busy  : std_ulogic;
      signal last  : std_ulogic;

      function final_slot(k : keeps_t) return natural is
      begin
        for i in k'reverse_range loop
          if or k(i) then
            return i;
          end if;
        end loop;
        return 0;
      end function;
    begin
      s_tready <= not busy;
      m_tdata  <= lanes(slot);
      m_tkeep  <= keeps(slot);
      m_tvalid <= busy;
      m_tlast  <= last when slot = final_slot(keeps) else '0';

      process (clk) is
      begin
        if rising_edge(clk) then
          if rst = '1' then
            busy <= '0';
            slot <= 0;
          elsif busy = '0' and s_tvalid = '1' then
            for i in lanes_t'range loop
              lanes(i) <= s_tdata(8 * OUT_BYTES * (i + 1) - 1 downto 8 * OUT_BYTES * i);
              keeps(i) <= s_tkeep(OUT_BYTES * (i + 1) - 1 downto OUT_BYTES * i);
            end loop;
            last <= s_tlast;
            busy <= '1';
            slot <= 0;
          elsif busy = '1' and m_tready = '1' then
            if slot = final_slot(keeps) then
              busy <= '0';
              slot <= 0;
            else
              slot <= slot + 1;
            end if;
          end if;
        end if;
      end process;
  end generate conv;
end architecture rtl;
