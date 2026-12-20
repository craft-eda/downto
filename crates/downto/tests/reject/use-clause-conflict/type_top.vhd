use work.dma_fsm.all;
use work.irq_fsm.all;

entity dma_engine is
  port (
    clk, start, beat_done, last : in bit;
    busy : out bit;
    irq  : out bit_vector(IRQ_LINES - 1 downto 0)
  );
end entity dma_engine;

architecture rtl of dma_engine is
  signal state : state_t := IDLE;
begin
  step : process (clk) is
  begin
    if clk'event and clk = '1' then
      case state is
        when IDLE  => if start = '1' then state <= FETCH; end if;
        when FETCH => state <= WRITE;
        when WRITE => if beat_done = '1' then state <= DONE when last = '1' else FETCH; end if;
        when DONE  => state <= IDLE;
      end case;
    end if;
  end process step;
  busy <= '0' when state = IDLE else '1';
  irq  <= (0 => '1', others => '0') when state = DONE else (others => '0');
end architecture rtl;
