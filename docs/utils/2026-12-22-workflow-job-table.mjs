import { readFile } from 'node:fs/promises'
import { join } from 'node:path'

const WORKFLOWS_DIR = join(import.meta.dir, '..', '..', '.github', 'workflows')
const WORKFLOW_FILES = ['ci.yml', 'release.yml', 'cache-warm.yml']
const UPLOAD_ACTION = 'actions/upload-artifact@'
const DOWNLOAD_ACTION = 'actions/download-artifact@'
const RUN_FLAG = '--run'

const loadWorkflow = async (file) => Bun.YAML.parse(await readFile(join(WORKFLOWS_DIR, file), 'utf8'))

const listNeeds = (job) => [job.needs ?? []].flat()

const listArtifacts = (job, action) => job.steps.filter((step) => step.uses?.startsWith(action)).map((step) => step.with.name)

const findProblems = (file, jobs) =>
    Object.entries(jobs).flatMap(([name, job]) => {
        const needs = listNeeds(job)
        const uploaded = needs.flatMap((need) => (jobs[need] ? listArtifacts(jobs[need], UPLOAD_ACTION) : []))
        return [
            ...needs.filter((need) => !jobs[need]).map((need) => `${file} ${name}: needs unknown job ${need}`),
            ...listArtifacts(job, DOWNLOAD_ACTION)
                .filter((artifact) => !uploaded.includes(artifact))
                .map((artifact) => `${file} ${name}: no needed job uploads ${artifact}`),
        ]
    })

const describeStep = (step) => step.name ?? step.id ?? step.uses

const printTable = async () => {
    const workflows = await Promise.all(WORKFLOW_FILES.map(async (file) => [file, (await loadWorkflow(file)).jobs]))
    console.log('| workflow | job | needs | if | upload | download | steps |')
    console.log('| --- | --- | --- | --- | --- | --- | --- |')
    for (const [file, jobs] of workflows) {
        for (const [name, job] of Object.entries(jobs)) {
            const cells = [
                file,
                name,
                listNeeds(job).join(', '),
                job.if ?? '',
                listArtifacts(job, UPLOAD_ACTION).join(', '),
                listArtifacts(job, DOWNLOAD_ACTION).join(', '),
                job.steps.map(describeStep).join(' → '),
            ]
            console.log(`| ${cells.join(' | ')} |`)
        }
    }
    const problems = workflows.flatMap(([file, jobs]) => findProblems(file, jobs))
    problems.forEach((problem) => console.error(problem))
    process.exitCode = problems.length === 0 ? 0 : 1
}

const printRun = async (file, jobName, stepName) => {
    const { jobs } = await loadWorkflow(file)
    process.stdout.write(jobs[jobName].steps.find((step) => step.name === stepName).run)
}

const [flag, ...target] = process.argv.slice(2)
await (flag === RUN_FLAG ? printRun(...target) : printTable())
