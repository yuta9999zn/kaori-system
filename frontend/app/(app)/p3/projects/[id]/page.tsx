import ProjectDetailPage from '@/components/p3/templates/03-project-detail';
export default function Page({ params }: { params: { id: string } }) {
  return <ProjectDetailPage projectId={params.id} />;
}
