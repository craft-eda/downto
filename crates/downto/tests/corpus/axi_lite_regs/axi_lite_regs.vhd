library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library bus_lib;
use bus_lib.axi_lite_pkg.all;

entity axi_lite_regs is
  generic (
    VERSION  : natural := 16#0102#;
    NUM_IRQS : positive range 1 to 32 := 8
  );
  port (
    clk      : in  std_ulogic;
    rst_n    : in  std_ulogic;
    m2s      : in  axi_m2s_t;
    s2m      : out axi_s2m_t;
    irq_src  : in  std_ulogic_vector(NUM_IRQS - 1 downto 0);
    irq      : out std_ulogic;
    control  : out data_t;
    scratch  : out data_t
  );
end entity axi_lite_regs;

architecture rtl of axi_lite_regs is
  type reg_map_t is array (natural range <>) of field_t;

  constant REG_MAP : reg_map_t(0 to 5)(name(1 to 8)) := (
    0 => (name => "identity", offset => 16#000#, mode => RO,  reset => x"D0E7" & std_ulogic_vector(to_unsigned(VERSION, 16))),
    1 => (name => "control ", offset => 16#004#, mode => RW,  reset => (0 => '1', others => '0')),
    2 => (name => "status  ", offset => 16#008#, mode => RO,  reset => (others => '0')),
    3 => (name => "irq_pend", offset => 16#00C#, mode => W1C, reset => (others => '0')),
    4 => (name => "irq_mask", offset => 16#010#, mode => RW,  reset => (others => '1')),
    5 => (name => "scratch ", offset => 16#100#, mode => WO,  reset => x"DEAD_BEEF"));

  type data_vector is array (natural range <>) of data_t;

  function lookup(addr : addr_t) return integer is
  begin
    for i in REG_MAP'range loop
      if to_integer(unsigned(addr)) = REG_MAP(i).offset then
        return i;
      end if;
    end loop;
    return -1;
  end function;

  function resets return data_vector is
    variable v : data_vector(REG_MAP'range);
  begin
    for i in REG_MAP'range loop
      v(i) := REG_MAP(i).reset;
    end loop;
    return v;
  end function;

  signal regs    : data_vector(REG_MAP'range);
  signal aw_seen : boolean;
  signal w_seen  : boolean;
  signal aw_addr : addr_t;
  signal w_data  : w_t;
  signal pending : std_ulogic_vector(NUM_IRQS - 1 downto 0);
  alias status   : data_t is regs(2);
  alias mask     : data_t is regs(4);
begin
  irq     <= or (pending and mask(NUM_IRQS - 1 downto 0));
  control <= regs(1);
  scratch <= regs(5);

  process (clk) is
    variable index : integer;
  begin
    if rising_edge(clk) then
      if rst_n = '0' then
        regs    <= resets;
        pending <= (others => '0');
        aw_seen <= false;
        w_seen  <= false;
        s2m     <= (awready => '0', wready => '0', arready => '0',
                    b => (resp => RESP_OKAY, valid => '0'),
                    r => (data => (others => '0'), resp => RESP_OKAY, valid => '0'));
      else
        pending <= pending or irq_src;
        status  <= (status'high downto NUM_IRQS => '0') & pending;
        s2m.awready <= '0';
        s2m.wready  <= '0';
        s2m.arready <= '0';

        if m2s.aw.valid = '1' and not aw_seen then
          aw_addr     <= m2s.aw.addr;
          aw_seen     <= true;
          s2m.awready <= '1';
        end if;
        if m2s.w.valid = '1' and not w_seen then
          w_data     <= m2s.w;
          w_seen     <= true;
          s2m.wready <= '1';
        end if;

        if aw_seen and w_seen and s2m.b.valid = '0' then
          index := lookup(aw_addr);
          s2m.b.valid <= '1';
          if index < 0 then
            s2m.b.resp <= RESP_DECERR;
          else
            s2m.b.resp <= RESP_OKAY;
            case REG_MAP(index).mode is
              when RW | WO =>
                regs(index) <= apply_strobe(regs(index), w_data.data, w_data.strb);
              when W1C =>
                pending <= pending and not w_data.data(NUM_IRQS - 1 downto 0);
              when RO =>
                s2m.b.resp <= RESP_SLVERR;
            end case;
          end if;
        elsif s2m.b.valid = '1' and m2s.bready = '1' then
          s2m.b.valid <= '0';
          aw_seen     <= false;
          w_seen      <= false;
        end if;

        if m2s.ar.valid = '1' and s2m.r.valid = '0' then
          index := lookup(m2s.ar.addr);
          s2m.arready <= '1';
          s2m.r.valid <= '1';
          if index < 0 then
            s2m.r <= (data => (others => '0'), resp => RESP_DECERR, valid => '1');
          elsif REG_MAP(index).mode = WO then
            s2m.r.data <= (others => '0');
            s2m.r.resp <= RESP_OKAY;
          else
            s2m.r.data <= regs(index);
            s2m.r.resp <= RESP_OKAY;
          end if;
        elsif m2s.rready = '1' then
          s2m.r.valid <= '0';
        end if;
      end if;
    end if;
  end process;
end architecture rtl;
