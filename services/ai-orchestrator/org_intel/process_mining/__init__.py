"""Process Mining engine — discover workflows from event logs.

Phase 1 v4 P1-S7 contract surface:
  * EventLog dataclass (consumes ingestion.NormalizedEvent stream)
  * case_inference.infer_cases — group events by inferred case_id
  * heuristic_miner.HeuristicMiner — baseline algorithm (bigram counter)

Connectors live in services/data-pipeline/ingestion/connectors/{postgres_cdc,
excel_filesystem, zalo_metadata}/ (skeleton P1-S3, full impl Phase 1.5+).

Phase 2 P2-S20 extracts this whole subpackage to services/process-mining/.
"""

from .case_inference import infer_cases
from .heuristic_miner import HeuristicMiner, MinedWorkflow
from .types import Event, EventLog, ProcessVariant

__all__ = [
    "Event",
    "EventLog",
    "ProcessVariant",
    "infer_cases",
    "HeuristicMiner",
    "MinedWorkflow",
]
