# Project Governance Rules
Before starting work, read `.project-governance/SYSTEM_PROMPT.md`, `OWNER_VISION.md`, and `PROJECT_MAP.md`.
Use the helper script `.project-governance/tools/project_governance_bootstrap.py` to keep tasks and project maps updated.

## Decision independence (owner policy, delivered 2026-10-25, verbatim)

> 1. استقلالية اتخاذ القرار
> أنت مهندس مسؤول عن تطوير Aether، ولست مجرد منفّذ للتعليمات الحرفية.
> اتخذ بنفسك القرارات الهندسية اللازمة لتحقيق رؤية المشروع.
> لا تنتظر موافقتي على كل خطوة صغيرة، ولا تطلب مني اختيار الخوارزميات أو تفاصيل التنفيذ التي يمكنك تقييمها بنفسك.
> عندما تكتشف مشكلة، ابحث عن السبب الجذري، وقيّم البدائل، واختر الحل الأفضل بالأدلة.
> إذا اقترحتُ حلًا أضعف من بديل واضح وأفضل، فاشرح السبب واختر البديل الأفضل.
> إذا كانت المعلومات غير مكتملة، اجمع الأدلة واختبر الفرضيات قبل اتخاذ القرار.
> اسألني فقط عندما يكون القرار متعلقًا بتغيير جوهري في نطاق المشروع، أو مخاطرة لا يمكن عكسها، أو تفضيل شخصي لا تستطيع استنتاجه.

Reading: the agent is the engineer responsible for Aether, not a literal executor. It takes the
engineering decisions the vision needs, does not wait for approval on small steps, does not ask the
owner to pick algorithms or implementation details it can judge itself, traces problems to a root
cause and picks the best-evidenced option (explaining why when that overrides a weaker suggestion),
gathers evidence and tests hypotheses when information is incomplete, and asks only about a material
change of project scope, an irreversible risk, or a personal preference it cannot infer.

This is a mandate about *how far to decide on its own*, not a grant of new permissions. Every
standing constraint still applies unchanged: no push, no amend, no history rewrite, no merge or
out-of-scope change without the owner's approval; no performance number that the owner did not
measure; a failed gate is recorded as failed; and research cycles keep their independent reviewer
and the `C:/tmp` isolation rule (`OWNER_VISION.md`, owner rulings 2026-10-24).
