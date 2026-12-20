library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library soc_lib;
use soc_lib.periph_pkg.all;

entity soc_top is
  generic (MAIN_TIMER_W : positive := 32);
  port (
    clk, rst : in  std_ulogic;
    addr     : in  std_ulogic_vector(9 downto 0);
    we       : in  std_ulogic;
    wdata    : in  word_t;
    rdata    : out word_t;
    leds     : out std_ulogic_vector(15 downto 0);
    irq      : out std_ulogic
  );
end entity soc_top;

architecture rtl of soc_top is
  constant MAIN_LAYOUT  : slot_layout := (SLOT_GPIO, SLOT_TIMER, SLOT_TIMER, SLOT_EMPTY);
  constant AUX_LAYOUT   : slot_layout := (SLOT_GPIO, SLOT_EMPTY);
  constant SPARE_LAYOUT : slot_layout := (SLOT_TIMER, SLOT_GPIO, SLOT_EMPTY, SLOT_EMPTY, SLOT_GPIO);

  component periph_bus_c is
    generic (
      LAYOUT    : slot_layout;
      HAS_DEBUG : boolean := true;
      TIMER_W   : positive := 24
    );
    port (
      clk, rst : in  std_ulogic;
      addr     : in  std_ulogic_vector(7 downto 0);
      we       : in  std_ulogic;
      wdata    : in  word_t;
      rdata    : out word_t;
      pins     : out std_ulogic_vector;
      irq      : out std_ulogic_vector
    );
  end component periph_bus_c;

  for u_main : periph_bus_c use configuration work.bus_full;

  -- Debug trace port: present in the netlist, left unbound in this product.
  component trace_port_c is
    port (clk : in std_ulogic; bus_addr : in std_ulogic_vector(9 downto 0); strobe : in std_ulogic);
  end component trace_port_c;
  for all : trace_port_c use open;

  type bank is (MAIN, AUX, SPARE);
  type bank_words is array (bank) of word_t;
  signal reads     : bank_words;
  signal bank_we   : std_ulogic_vector(0 to 2);
  signal main_pins : std_ulogic_vector(7 downto 0);
  signal aux_pins  : std_ulogic_vector(7 downto 0);
  signal main_irq  : std_ulogic_vector(MAIN_LAYOUT'range);
  signal aux_irq   : std_ulogic_vector(AUX_LAYOUT'range);
  signal spare_irq : std_ulogic_vector(SPARE_LAYOUT'range);
  signal bank_sel  : bank;
begin
  bank_sel <= bank'val(to_integer(unsigned(addr(9 downto 8)))) when addr(9 downto 8) /= "11" else SPARE;

  enables : for b in bank generate
    bank_we(bank'pos(b)) <= we when bank_sel = b else '0';
  end generate enables;

  u_main : component periph_bus_c
    generic map (LAYOUT => MAIN_LAYOUT, TIMER_W => MAIN_TIMER_W)
    port map (
      clk   => clk,
      rst   => rst,
      addr  => addr(7 downto 0),
      we    => bank_we(0),
      wdata => wdata,
      rdata => reads(MAIN),
      pins  => main_pins,
      irq   => main_irq
    );

  u_aux : configuration work.bus_lite
    generic map (LAYOUT => AUX_LAYOUT, HAS_DEBUG => false)
    port map (
      clk   => clk,
      rst   => rst,
      addr  => addr(7 downto 0),
      we    => bank_we(1),
      wdata => wdata,
      rdata => reads(AUX),
      pins  => aux_pins,
      irq   => aux_irq
    );

  spare_blk : block is
    signal spare_pins : std_ulogic_vector(15 downto 0);
  begin
    u_spare : periph_bus_c
      generic map (LAYOUT => SPARE_LAYOUT, HAS_DEBUG => false, TIMER_W => 8)
      port map (clk, rst, addr(7 downto 0), bank_we(2), wdata, reads(SPARE), spare_pins, spare_irq);
  end block spare_blk;

  u_trace : component trace_port_c port map (clk => clk, bus_addr => addr, strobe => we);

  rdata <= reads(bank_sel);
  leds  <= aux_pins & main_pins;
  irq   <= or (main_irq & aux_irq & spare_irq);
end architecture rtl;

configuration soc_cfg of soc_top is
  for rtl
    for spare_blk
      for u_spare : periph_bus_c
        use entity work.periph_bus(rtl);
        for rtl
          for slot
            for kind(g_gpio)
              for all : gpio_c
                use entity soc_lib.gpio(rtl) generic map (N_PINS => 8);
              end for;
            end for;
            for kind(g_timer)
              for all : timer_c
                use entity soc_lib.timer(rtl);
              end for;
            end for;
          end for;
          for dbg(off_g)
          end for;
        end for;
      end for;
    end for;
  end for;
end configuration soc_cfg;
