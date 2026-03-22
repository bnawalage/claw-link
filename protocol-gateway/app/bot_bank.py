"""
Bot Bank: Credit-gating middleware for OpenClaw sub-agents.

The Bot Bank issues a fixed credit budget per agent per task session.
If an agent exhausts its credits (e.g. stuck in an infinite API loop),
further requests are rejected and the session is terminated.
"""

from __future__ import annotations

import threading
from dataclasses import dataclass, field
from typing import Dict, Optional


class CreditExhausted(Exception):
    """Raised when an agent has run out of credits."""
    pass


@dataclass
class CreditAccount:
    agent_id: str
    balance: float
    max_credits: float

    def deduct(self, cost: float) -> float:
        """Deduct `cost` credits. Raises CreditExhausted if balance runs dry."""
        if self.balance <= 0:
            raise CreditExhausted(
                f"Agent '{self.agent_id}' has exhausted its credit budget "
                f"(max={self.max_credits}). Task terminated."
            )
        self.balance = max(0.0, self.balance - cost)
        return self.balance

    @property
    def is_depleted(self) -> bool:
        return self.balance <= 0


class BotBank:
    """
    Thread-safe credit store for all active agent sessions.

    Usage:
        bank = BotBank(default_credits=100.0)
        bank.issue(agent_id="my-bot", credits=50.0)
        bank.deduct(agent_id="my-bot", cost=10.0)
    """

    def __init__(self, default_credits: float = 100.0):
        self._accounts: Dict[str, CreditAccount] = {}
        self._lock = threading.Lock()
        self.default_credits = default_credits

    def issue(self, agent_id: str, credits: Optional[float] = None) -> CreditAccount:
        """Issue a new credit account (or reset existing) for an agent."""
        budget = credits if credits is not None else self.default_credits
        with self._lock:
            account = CreditAccount(
                agent_id=agent_id,
                balance=budget,
                max_credits=budget,
            )
            self._accounts[agent_id] = account
            return account

    def deduct(self, agent_id: str, cost: float = 1.0) -> float:
        """
        Deduct credits from an agent's account.
        Auto-issues a new account with default credits if not found.
        Returns remaining balance.
        """
        with self._lock:
            if agent_id not in self._accounts:
                self.issue(agent_id)
            return self._accounts[agent_id].deduct(cost)

    def balance(self, agent_id: str) -> Optional[float]:
        with self._lock:
            acc = self._accounts.get(agent_id)
            return acc.balance if acc else None

    def revoke(self, agent_id: str) -> None:
        """Remove an agent's account (session ended)."""
        with self._lock:
            self._accounts.pop(agent_id, None)

    def status(self) -> Dict[str, dict]:
        with self._lock:
            return {
                aid: {"balance": acc.balance, "max": acc.max_credits}
                for aid, acc in self._accounts.items()
            }
