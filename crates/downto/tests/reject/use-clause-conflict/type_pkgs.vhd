package dma_fsm is
  type state_t is (IDLE, FETCH, WRITE, DONE);
end package dma_fsm;

package irq_fsm is
  type state_t is (QUIET, PENDING, SERVICING);
  constant IRQ_LINES : positive := 4;
end package irq_fsm;
